//! The TideScript parser (milestone M2).
//!
//! A recursive-descent parser implementing `specification/GRAMMAR.ebnf` 1:1:
//! **one function per production**, named after the production. The structure
//! was derived from the retired Python prototype (archived in
//! `tests/grammar/archive/`), which was itself transcribed from the EBNF —
//! where the prototype and the EBNF disagree, the EBNF wins.
//!
//! Two properties matter beyond "it parses":
//!
//! * **Every node carries a span**, so later stages (diagnostics, LSP, doc
//!   extraction) never have to retrofit source locations.
//! * **One parse reports every syntax error in the file**, not just the first
//!   (`specification/COMPILER_READINESS.md` §5). Recovery resynchronizes at
//!   statement boundaries (`;`) and item boundaries, and never swallows a
//!   block closer (`end`, `otherwise`, `case`) — D3's single-`end` rule makes
//!   `end` placement load-bearing.

use tds_ast::*;
use tds_lexer::{Keyword, Op, Punct, Span, Token, TokenKind};

use crate::diagnostic::{SyntaxDiagnostic, SyntaxErrorCode};

/// A marker that a syntax error was recorded. The diagnostic itself is in
/// [`Parser::diagnostics`]; this type only signals "this production failed".
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SyntaxError;

/// The outcome of parsing a file.
#[derive(Clone, Debug, Default)]
pub struct ParseResult {
    /// The parsed unit, when the file was structurally complete.
    pub unit: Option<Unit>,
    /// Every syntax error found.
    pub diagnostics: Vec<SyntaxDiagnostic>,
}

impl ParseResult {
    /// True when the file parsed without a single syntax error.
    pub fn is_ok(&self) -> bool {
        self.diagnostics.is_empty()
    }
}

/// A recursive-descent parser over a token stream.
pub struct Parser {
    tokens: Vec<Token>,
    /// Doc comments (`///`) that precede each token, index-aligned with
    /// `tokens`. Doc comments are retained for the documentation tooling
    /// (M5) but are otherwise invisible to the grammar.
    docs: Vec<Vec<String>>,
    index: usize,
    diagnostics: Vec<SyntaxDiagnostic>,
}

impl Parser {
    /// Build a parser from a lexed token stream.
    ///
    /// Doc comments are removed from the token stream and attached to the
    /// token that follows them.
    pub fn new(raw_tokens: Vec<Token>) -> Self {
        let mut tokens = Vec::new();
        let mut docs = Vec::new();
        let mut pending: Vec<String> = Vec::new();

        for token in raw_tokens {
            if token.kind == TokenKind::DocComment {
                pending.push(token.text.clone());
                continue;
            }
            tokens.push(token);
            docs.push(std::mem::take(&mut pending));
        }

        Parser {
            tokens,
            docs,
            index: 0,
            diagnostics: Vec::new(),
        }
    }

    /// Parse a complete unit file.
    pub fn parse_unit_file(&mut self) -> ParseResult {
        let result = self.unit_file();
        ParseResult {
            unit: result.ok(),
            diagnostics: std::mem::take(&mut self.diagnostics),
        }
    }

    // ----------------------------------------------------------------------
    // token helpers
    // ----------------------------------------------------------------------

    fn peek(&self) -> &Token {
        &self.tokens[self.index.min(self.tokens.len() - 1)]
    }

    fn peek_at(&self, ahead: usize) -> &Token {
        &self.tokens[(self.index + ahead).min(self.tokens.len() - 1)]
    }

    fn advance(&mut self) -> Token {
        let token = self.peek().clone();
        if self.index < self.tokens.len() - 1 {
            self.index += 1;
        }
        token
    }

    fn at_eof(&self) -> bool {
        self.peek().kind == TokenKind::Eof
    }

    fn at_keyword(&self, keyword: Keyword) -> bool {
        self.peek().kind == TokenKind::Keyword(keyword)
    }

    fn at_op(&self, op: Op) -> bool {
        self.peek().kind == TokenKind::Operator(op)
    }

    fn at_punct(&self, punct: Punct) -> bool {
        self.peek().kind == TokenKind::Punct(punct)
    }

    fn at_ident(&self) -> bool {
        self.peek().kind == TokenKind::Ident
    }

    fn accept_keyword(&mut self, keyword: Keyword) -> bool {
        if self.at_keyword(keyword) {
            self.advance();
            true
        } else {
            false
        }
    }

    fn accept_op(&mut self, op: Op) -> bool {
        if self.at_op(op) {
            self.advance();
            true
        } else {
            false
        }
    }

    fn accept_punct(&mut self, punct: Punct) -> bool {
        if self.at_punct(punct) {
            self.advance();
            true
        } else {
            false
        }
    }

    /// The doc comments attached to the current token, cleared so that they
    /// attach to exactly one declaration.
    fn take_docs(&mut self) -> Vec<String> {
        let index = self.index.min(self.docs.len() - 1);
        std::mem::take(&mut self.docs[index])
    }

    fn error(&mut self, code: SyntaxErrorCode, message: impl Into<String>, span: Span) -> SyntaxError {
        self.diagnostics
            .push(SyntaxDiagnostic::error(code, message, span));
        SyntaxError
    }

    /// Record a syntax error with an extra guidance line.
    fn error_help(
        &mut self,
        code: SyntaxErrorCode,
        message: impl Into<String>,
        span: Span,
        help: impl Into<String>,
    ) -> SyntaxError {
        self.diagnostics
            .push(SyntaxDiagnostic::error(code, message, span).with_help(help));
        SyntaxError
    }

    fn expect_keyword(&mut self, keyword: Keyword) -> Result<Span, SyntaxError> {
        if self.at_keyword(keyword) {
            return Ok(self.advance().span);
        }
        let token = self.peek().clone();
        Err(self.error(
            SyntaxErrorCode::MissingToken,
            format!("expected `{}`, found {}", keyword.as_str(), describe(&token)),
            token.span,
        ))
    }

    fn expect_op(&mut self, op: Op) -> Result<Span, SyntaxError> {
        if self.at_op(op) {
            return Ok(self.advance().span);
        }
        let token = self.peek().clone();
        Err(self.error(
            SyntaxErrorCode::MissingToken,
            format!("expected `{}`, found {}", op.as_str(), describe(&token)),
            token.span,
        ))
    }

    fn expect_punct(&mut self, punct: Punct) -> Result<Span, SyntaxError> {
        if self.at_punct(punct) {
            return Ok(self.advance().span);
        }
        let token = self.peek().clone();
        Err(self.error(
            SyntaxErrorCode::MissingToken,
            format!("expected `{}`, found {}", punct.as_str(), describe(&token)),
            token.span,
        ))
    }

    /// Consume a `;`, or report its absence and carry on as if it were there.
    ///
    /// **Inserting** the missing semicolon — rather than skipping tokens
    /// until the next one — is what lets one parse report several
    /// independent errors: the statement after the missing `;` is still
    /// parsed, so its own mistakes are found too
    /// (`specification/COMPILER_READINESS.md` §5).
    fn expect_semicolon(&mut self) -> Span {
        if self.accept_punct(Punct::Semicolon) {
            return self.previous_span();
        }
        let token = self.peek().clone();
        self.error(
            SyntaxErrorCode::MissingToken,
            format!("expected `;`, found {}", describe(&token)),
            token.span,
        );
        self.previous_span()
    }

    /// Expect an identifier. A keyword here is reported with its own code,
    /// because "you used a keyword as a name" is a different mistake from
    /// "this token makes no sense here".
    fn expect_ident(&mut self, what: &str) -> Result<Ident, SyntaxError> {
        let token = self.peek().clone();
        match token.kind {
            TokenKind::Ident => {
                self.advance();
                Ok(Ident::new(token.span, token.text))
            }
            TokenKind::Keyword(keyword) if keyword.is_reserved() => Err(self.error_help(
                SyntaxErrorCode::KeywordAsIdentifier,
                format!(
                    "expected {}, found the reserved keyword `{}`",
                    what,
                    keyword.as_str()
                ),
                token.span,
                "reserved keywords have no production in the grammar yet — they are locked \
                 so that future syntax cannot break user code",
            )),
            TokenKind::Keyword(keyword) => Err(self.error(
                SyntaxErrorCode::KeywordAsIdentifier,
                format!(
                    "expected {}, found the keyword `{}`",
                    what,
                    keyword.as_str()
                ),
                token.span,
            )),
            _ => Err(self.error(
                SyntaxErrorCode::UnexpectedToken,
                format!("expected {}, found {}", what, describe(&token)),
                token.span,
            )),
        }
    }

    /// Parse an expression in a position where an assignment is not allowed.
    ///
    /// D1: assignment is a **statement**, never an expression. `when x = 1 do`
    /// is therefore not a comparison — it is a misplaced assignment, and it
    /// gets its own diagnostic rather than a confusing "expected `do`".
    fn condition_expression(&mut self) -> Result<Expr, SyntaxError> {
        let expr = self.expression()?;
        if let Some(op) = self.peek_assign_op() {
            let token = self.peek().clone();
            return Err(self.error_help(
                SyntaxErrorCode::UnexpectedToken,
                format!("`{}` is an assignment, not an expression (D1)", op.as_str()),
                token.span,
                "an assignment is a statement; write the condition as an expression and \
                 move the assignment into a statement of its own",
            ));
        }
        Ok(expr)
    }

    /// Report an unexpected token where a construct was expected.
    fn unexpected(&mut self, what: &str) -> SyntaxError {
        let token = self.peek().clone();
        self.error(
            SyntaxErrorCode::UnexpectedToken,
            format!("expected {}, found {}", what, describe(&token)),
            token.span,
        )
    }

    // ----------------------------------------------------------------------
    // recovery
    // ----------------------------------------------------------------------

    /// Skip to the next statement boundary: a `;` (consumed), a statement
    /// starter, a block closer, or the end of the file.
    ///
    /// Block closers are never consumed — D3's single-`end` rule means an
    /// `end` in the wrong place must be reported, not skipped.
    fn synchronize_statement(&mut self) {
        loop {
            if self.at_eof() {
                return;
            }
            if self.at_punct(Punct::Semicolon) {
                self.advance();
                return;
            }
            if self.at_keyword(Keyword::End)
                || self.at_keyword(Keyword::Otherwise)
                || self.at_keyword(Keyword::Case)
            {
                return;
            }
            if self.starts_statement() {
                return;
            }
            self.advance();
        }
    }

    /// Skip to the next item boundary: an item starter keyword or the end of
    /// the file. The starter itself is not consumed.
    fn synchronize_item(&mut self) {
        loop {
            if self.at_eof() {
                return;
            }
            if self.starts_item() {
                return;
            }
            self.advance();
        }
    }

    fn starts_statement(&self) -> bool {
        matches!(
            self.peek().kind,
            TokenKind::Keyword(
                Keyword::Var
                    | Keyword::Const
                    | Keyword::Give
                    | Keyword::Stop
                    | Keyword::Next
                    | Keyword::When
                    | Keyword::While
                    | Keyword::Loop
                    | Keyword::For
                    | Keyword::Each
                    | Keyword::Do
                    | Keyword::Unsafe
                    | Keyword::Defer
                    | Keyword::Arena
            )
        )
    }

    fn starts_item(&self) -> bool {
        matches!(
            self.peek().kind,
            TokenKind::Keyword(
                Keyword::Fn
                    | Keyword::Unsafe
                    | Keyword::Const
                    | Keyword::Var
                    | Keyword::Record
                    | Keyword::Enum
                    | Keyword::Type
                    | Keyword::Security
                    | Keyword::Foreign
                    | Keyword::Open
                    | Keyword::Bring
            )
        )
    }

    // ----------------------------------------------------------------------
    // 1. COMPILATION UNIT
    // ----------------------------------------------------------------------

    /// `unit_file = [ shebang ] , { ws_or_comment } , unit_decl ,
    ///              { import_decl } , { top_decl } , eof ;`
    fn unit_file(&mut self) -> Result<Unit, SyntaxError> {
        let start = self.peek().span.start;
        let docs = self.take_docs();

        // The shebang is consumed by the lexer as trivia.
        let path = self.unit_decl()?;

        let mut imports = Vec::new();
        while self.at_keyword(Keyword::Bring) {
            let before = self.index;
            match self.import_decl() {
                Ok(import) => imports.push(import),
                Err(error) => {
                    self.synchronize_item();
                    if self.index == before {
                        self.advance();
                    }
                    if self.at_eof() {
                        return Err(error);
                    }
                }
            }
        }

        let mut items = Vec::new();
        while !self.at_eof() {
            let before = self.index;
            match self.top_decl() {
                Ok(item) => items.push(item),
                Err(_) => {
                    self.synchronize_item();
                    if self.index == before {
                        self.advance();
                    }
                }
            }
        }

        let end = self.peek().span.end;
        Ok(Unit {
            span: Span::new(start, end),
            path,
            imports,
            items,
            docs,
        })
    }

    /// `unit_decl = "unit" , dotted_identifier , ";" ;`
    fn unit_decl(&mut self) -> Result<Vec<Ident>, SyntaxError> {
        self.expect_keyword(Keyword::Unit)?;
        let path = self.dotted_identifier()?;
        self.expect_semicolon();
        Ok(path)
    }

    /// `dotted_identifier = identifier , { "." , identifier } ;`
    fn dotted_identifier(&mut self) -> Result<Vec<Ident>, SyntaxError> {
        let mut path = vec![self.expect_ident("a unit path segment")?];
        while self.accept_punct(Punct::Dot) {
            path.push(self.expect_ident("a unit path segment")?);
        }
        Ok(path)
    }

    /// `import_decl = "bring" , dotted_identifier , [ "as" , identifier ] , ";" ;`
    fn import_decl(&mut self) -> Result<Import, SyntaxError> {
        let start = self.peek().span.start;
        self.expect_keyword(Keyword::Bring)?;
        let path = self.dotted_identifier()?;
        let alias = if self.accept_keyword(Keyword::As) {
            Some(self.expect_ident("an import alias")?)
        } else {
            None
        };
        let end = self.expect_semicolon();
        Ok(Import {
            span: Span::new(start, end.end),
            path,
            alias,
        })
    }

    // ----------------------------------------------------------------------
    // 2. TOP-LEVEL ITEMS
    // ----------------------------------------------------------------------

    /// `top_decl = fn_decl | const_decl | var_decl | record_decl |
    ///             enum_decl | type_alias | security_decl | foreign_decl ;`
    fn top_decl(&mut self) -> Result<Item, SyntaxError> {
        let docs = self.take_docs();
        let visibility = self.visibility()?;

        let item = match self.peek().kind {
            TokenKind::Keyword(Keyword::Fn) | TokenKind::Keyword(Keyword::Unsafe) => {
                Item::Fn(self.fn_decl(visibility, docs)?)
            }
            TokenKind::Keyword(Keyword::Const) => Item::Const(self.const_decl(visibility, docs)?),
            TokenKind::Keyword(Keyword::Var) => Item::Var(self.var_decl(visibility, docs)?),
            TokenKind::Keyword(Keyword::Record) => Item::Record(self.record_decl(visibility, docs)?),
            TokenKind::Keyword(Keyword::Enum) => Item::Enum(self.enum_decl(visibility, docs)?),
            TokenKind::Keyword(Keyword::Type) => Item::TypeAlias(self.type_alias(visibility, docs)?),
            TokenKind::Keyword(Keyword::Security) => Item::Security(self.security_decl(docs)?),
            TokenKind::Keyword(Keyword::Foreign) => Item::Foreign(self.foreign_decl(docs)?),
            _ => {
                return Err(self.unexpected(
                    "a declaration (fn, const, var, record, enum, type, security or foreign)",
                ))
            }
        };
        Ok(item)
    }

    /// `visibility = [ "open" ] ;`
    ///
    /// `open` may only precede `fn`, `const`, `var`, `record`, `enum` or
    /// `type` — it is a visibility modifier, not a general prefix.
    fn visibility(&mut self) -> Result<Visibility, SyntaxError> {
        if !self.at_keyword(Keyword::Open) {
            return Ok(Visibility::Private);
        }
        let next = self.peek_at(1).clone();
        let allowed = matches!(
            next.kind,
            TokenKind::Keyword(
                Keyword::Fn
                    | Keyword::Const
                    | Keyword::Var
                    | Keyword::Record
                    | Keyword::Enum
                    | Keyword::Type
            )
        );
        if !allowed {
            let span = self.peek().span;
            return Err(self.error(
                SyntaxErrorCode::DeclarationNotAllowed,
                format!(
                    "`open` must precede a fn, const, var, record, enum or type declaration, found {}",
                    describe(&next)
                ),
                span,
            ));
        }
        self.advance();
        Ok(Visibility::Open)
    }

    /// `type_alias = visibility , "type" , identifier , [ type_params ] ,
    ///               "=" , type_expr , ";" ;`
    fn type_alias(
        &mut self,
        visibility: Visibility,
        docs: Vec<String>,
    ) -> Result<TypeAliasDecl, SyntaxError> {
        let start = self.peek().span.start;
        self.expect_keyword(Keyword::Type)?;
        let name = self.expect_ident("a type alias name")?;
        let type_params = self.type_params()?;
        self.expect_op(Op::Assign)?;
        let target = self.type_expr()?;
        let end = self.expect_semicolon();
        Ok(TypeAliasDecl {
            span: Span::new(start, end.end),
            visibility,
            name,
            type_params,
            target,
            docs,
        })
    }

    /// `const_decl = visibility , "const" , identifier , ":" , type_expr ,
    ///                ":=" , expression , ";" ;`
    fn const_decl(
        &mut self,
        visibility: Visibility,
        docs: Vec<String>,
    ) -> Result<ConstDecl, SyntaxError> {
        let start = self.peek().span.start;
        self.expect_keyword(Keyword::Const)?;
        let name = self.expect_ident("a constant name")?;
        let ty = self.required_unit_type()?;
        self.expect_op(Op::Declare)?;
        let init = self.expression()?;
        let end = self.expect_semicolon();
        Ok(ConstDecl {
            span: Span::new(start, end.end),
            visibility,
            name,
            ty,
            init,
            docs,
        })
    }

    /// `var_decl = visibility , "var" , identifier , ":" , type_expr ,
    ///             ":=" , expression , ";" ;`
    fn var_decl(
        &mut self,
        visibility: Visibility,
        docs: Vec<String>,
    ) -> Result<VarDecl, SyntaxError> {
        let start = self.peek().span.start;
 self.expect_keyword(Keyword::Var)?;
        let name = self.expect_ident("a variable name")?;
        let ty = self.required_unit_type()?;
        self.expect_op(Op::Declare)?;
        let init = self.expression()?;
        let end = self.expect_semicolon();
        Ok(VarDecl {
            span: Span::new(start, end.end),
            visibility,
            name,
            ty,
            init,
            docs,
        })
    }

    /// The type annotation of a unit-level binding.
    ///
    /// D2: unit-level bindings MUST be annotated — inference applies to
    /// local bindings only. `GRAMMAR.ebnf` requires the `:` here, so this is a
    /// syntax rule, not a typing rule.
    fn required_unit_type(&mut self) -> Result<TypeExpr, SyntaxError> {
        if !self.at_punct(Punct::Colon) {
            let token = self.peek().clone();
            return Err(self.error_help(
                SyntaxErrorCode::DeclarationNotAllowed,
                format!(
                    "a unit-level binding must carry an explicit type annotation, found {}",
                    describe(&token)
                ),
                token.span,
                "D2: unit-level bindings are part of the unit's interface and must be \
                 annotated; only local bindings may infer their type",
            ));
        }
        self.expect_punct(Punct::Colon)?;
        self.type_expr()
    }

    /// `fn_decl = visibility , [ "unsafe" ] , "fn" , identifier , [ type_params ] ,
    ///            "(" , [ param_list ] , ")" , [ "->" , type_expr ] ,
    ///            [ effect_list ] , fn_body ;`
    fn fn_decl(
        &mut self,
        visibility: Visibility,
        docs: Vec<String>,
    ) -> Result<FnDecl, SyntaxError> {
        let start = self.peek().span.start;
        let is_unsafe = self.accept_keyword(Keyword::Unsafe);
        self.expect_keyword(Keyword::Fn)?;
        let name = self.expect_ident("a function name")?;
        let type_params = self.type_params()?;
        let params = self.param_list()?;
        let return_type = if self.accept_op(Op::Arrow) {
            Some(self.type_expr()?)
        } else {
            None
        };
        let effects = self.effect_list()?;
        let body = self.fn_body()?;
        Ok(FnDecl {
            span: Span::new(start, body.span.end),
            visibility,
            is_unsafe,
            name,
            type_params,
            params,
            return_type,
            effects,
            body,
            docs,
        })
    }

    /// `effect_list = "effect" , effect_ref , { "," , effect_ref } ;`
    /// `effect_ref = identifier , { "." , identifier } ;`
    fn effect_list(&mut self) -> Result<Option<EffectList>, SyntaxError> {
        if !self.at_keyword(Keyword::Effect) {
            return Ok(None);
        }
        let start = self.advance().span.start;
        let mut effects = vec![self.effect_ref()?];
        while self.accept_punct(Punct::Comma) {
            effects.push(self.effect_ref()?);
        }
        Ok(Some(EffectList {
            span: Span::new(
                start,
                effects.last().map(|e| e.span.end).unwrap_or(start),
            ),
            effects,
        }))
    }

    fn effect_ref(&mut self) -> Result<EffectRef, SyntaxError> {
        let start = self.peek().span.start;
        let mut path = vec![self.expect_ident("an effect name")?];
        while self.accept_punct(Punct::Dot) {
            path.push(self.expect_ident("an effect name")?);
        }
        Ok(EffectRef {
            span: Span::new(start, path.last().unwrap().span.end),
            path,
        })
    }

    /// `param_list = param , { "," , param } , [ "," ] ;`
    /// `param = identifier , ":" , type_expr ;`
    fn param_list(&mut self) -> Result<Vec<Param>, SyntaxError> {
        self.expect_punct(Punct::LParen)?;
        let mut params = Vec::new();
        if !self.at_punct(Punct::RParen) {
            params.push(self.param()?);
            while self.accept_punct(Punct::Comma) {
                if self.at_punct(Punct::RParen) {
                    break;
                }
                params.push(self.param()?);
            }
        }
        self.expect_punct(Punct::RParen)?;
        Ok(params)
    }

    fn param(&mut self) -> Result<Param, SyntaxError> {
        let start = self.peek().span.start;
        let name = self.expect_ident("a parameter name")?;
        self.expect_punct(Punct::Colon)?;
        let ty = self.type_expr()?;
        Ok(Param {
            span: Span::new(start, ty.span().end),
            name,
            ty,
        })
    }

    /// `type_params = "[" , identifier , { "," , identifier } , [ "," ] , "]" ;`
    ///
    /// Angle brackets are *not* type parameters in TideScript — the grammar
    /// uses square brackets — so `<` gets a diagnostic of its own rather than
    /// a confusing "expected `do`" further along.
    fn type_params(&mut self) -> Result<Vec<Ident>, SyntaxError> {
        if self.at_op(Op::Lt) {
            let token = self.peek().clone();
            return Err(self.error_help(
                SyntaxErrorCode::UnexpectedToken,
                "angle brackets do not introduce type parameters",
                token.span,
                "TideScript spells type parameters with square brackets: `Box<T>` is \
                 written `Box[T]`",
            ));
        }
        if !self.at_punct(Punct::LBracket) {
            return Ok(Vec::new());
        }
        self.expect_punct(Punct::LBracket)?;
        let mut params = vec![self.expect_ident("a type parameter")?];
        while self.accept_punct(Punct::Comma) {
            if self.at_punct(Punct::RBracket) {
                break;
            }
            params.push(self.expect_ident("a type parameter")?);
        }
        self.expect_punct(Punct::RBracket)?;
        Ok(params)
    }

    /// `fn_body = "do" , { statement } , "end" ;`
    fn fn_body(&mut self) -> Result<Block, SyntaxError> {
        let start = self.peek().span.start;
        self.expect_keyword(Keyword::Do)?;
        let statements = self.statement_seq(false)?;
        let end = self.expect_keyword(Keyword::End)?;
        Ok(Block {
            span: Span::new(start, end.end),
            statements,
        })
    }

    // ----------------------------------------------------------------------
    // 3. RECORDS
    // ----------------------------------------------------------------------

    /// `record_decl = visibility , "record" , identifier , [ type_params ] ,
    ///                "do" , { record_member } , "end" ;`
    fn record_decl(
        &mut self,
        visibility: Visibility,
        docs: Vec<String>,
    ) -> Result<RecordDecl, SyntaxError> {
        let start = self.peek().span.start;
        self.expect_keyword(Keyword::Record)?;
        let name = self.expect_ident("a record name")?;
        let type_params = self.type_params()?;
        self.expect_keyword(Keyword::Do)?;

        let mut members = Vec::new();
        loop {
            if self.at_keyword(Keyword::Const) {
                let span = self.peek().span;
                return Err(self
                    .error(
                        SyntaxErrorCode::DeclarationNotAllowed,
                        "`const` is not permitted in a record body (D20): a bare field is \
                         immutable, prefix `var` to make it mutable",
                        span,
                    ));
            }
            if self.at_keyword(Keyword::Foreign) {
                let span = self.peek().span;
                return Err(self.error(
                    SyntaxErrorCode::DeclarationNotAllowed,
                    "a foreign declaration is unit-level only (D49): a record body accepts \
                     fields and methods",
                    span,
                ));
            }
            if self.at_keyword(Keyword::Var) || self.at_ident() {
                members.push(self.record_member()?);
            } else if self.at_keyword(Keyword::Fn) || self.at_keyword(Keyword::Unsafe) {
                members.push(self.record_member()?);
            } else {
                break;
            }
        }

        let end = self.expect_keyword(Keyword::End)?;
        Ok(RecordDecl {
            span: Span::new(start, end.end),
            visibility,
            name,
            type_params,
            members,
            docs,
        })
    }

    /// `record_member = field_decl | method_decl ;`
    fn record_member(&mut self) -> Result<RecordMember, SyntaxError> {
        if self.at_keyword(Keyword::Fn) || self.at_keyword(Keyword::Unsafe) {
            Ok(RecordMember::Method(self.method_decl()?))
        } else {
            Ok(RecordMember::Field(self.field_decl()?))
        }
    }

    /// `field_decl = [ "var" ] , identifier , ":" , type_expr ,
    ///               [ ":=" , expression ] , ";" ;`
    fn field_decl(&mut self) -> Result<FieldDecl, SyntaxError> {
        let start = self.peek().span.start;
        let mutable = self.accept_keyword(Keyword::Var);
        let name = self.expect_ident("a field name")?;
        self.expect_punct(Punct::Colon)?;
        let ty = self.type_expr()?;
        let default = if self.accept_op(Op::Declare) {
            Some(self.expression()?)
        } else {
            None
        };
        let end = self.expect_semicolon();
        Ok(FieldDecl {
            span: Span::new(start, end.end),
            mutable,
            name,
            ty,
            default,
            docs: Vec::new(),
        })
    }

    /// `method_decl = [ "unsafe" ] , "fn" , identifier , [ type_params ] ,
    ///                "(" , [ param_list ] , ")" , [ "->" , type_expr ] ,
    ///                fn_body ;`
    fn method_decl(&mut self) -> Result<FnDecl, SyntaxError> {
        let start = self.peek().span.start;
        let is_unsafe = self.accept_keyword(Keyword::Unsafe);
        self.expect_keyword(Keyword::Fn)?;
        let name = self.expect_ident("a method name")?;
        let type_params = self.type_params()?;
        let params = self.param_list()?;
        let return_type = if self.accept_op(Op::Arrow) {
            Some(self.type_expr()?)
        } else {
            None
        };
        let body = self.fn_body()?;
        Ok(FnDecl {
            span: Span::new(start, body.span.end),
            visibility: Visibility::Private,
            is_unsafe,
            name,
            type_params,
            params,
            return_type,
            effects: None,
            body,
            docs: Vec::new(),
        })
    }

    // ----------------------------------------------------------------------
    // 4. ENUMS
    // ----------------------------------------------------------------------

    /// `enum_decl = visibility , "enum" , identifier , [ type_params ] ,
    ///              "do" , { enum_variant } , { method_decl } , "end" ;`
    fn enum_decl(
        &mut self,
        visibility: Visibility,
        docs: Vec<String>,
    ) -> Result<EnumDecl, SyntaxError> {
        let start = self.peek().span.start;
        self.expect_keyword(Keyword::Enum)?;
        let name = self.expect_ident("an enum name")?;
        let type_params = self.type_params()?;
        self.expect_keyword(Keyword::Do)?;

        let mut variants = Vec::new();
        while self.at_keyword(Keyword::Case) {
            variants.push(self.enum_variant()?);
        }
        let mut methods = Vec::new();
        while self.at_keyword(Keyword::Fn) || self.at_keyword(Keyword::Unsafe) {
            methods.push(self.method_decl()?);
        }

        let end = self.expect_keyword(Keyword::End)?;
        Ok(EnumDecl {
            span: Span::new(start, end.end),
            visibility,
            name,
            type_params,
            variants,
            methods,
            docs,
        })
    }

    /// `enum_variant = "case" , identifier , [ "(" , payload_list , ")" ] , ";" ;`
    fn enum_variant(&mut self) -> Result<EnumVariant, SyntaxError> {
        let start = self.peek().span.start;
        self.expect_keyword(Keyword::Case)?;
        let name = self.expect_ident("an enum variant name")?;
        let mut payload = Vec::new();
        if self.accept_punct(Punct::LParen) {
            payload = self.payload_list()?;
            self.expect_punct(Punct::RParen)?;
        }
        let end = self.expect_semicolon();
        Ok(EnumVariant {
            span: Span::new(start, end.end),
            name,
            payload,
            docs: Vec::new(),
        })
    }

    /// `payload_list = named_payload , { "," , named_payload } , [ "," ] ;`
    /// `named_payload = identifier , ":" , type_expr ;`
    fn payload_list(&mut self) -> Result<Vec<NamedPayload>, SyntaxError> {
        let mut payload = vec![self.named_payload()?];
        while self.accept_punct(Punct::Comma) {
            if self.at_punct(Punct::RParen) {
                break;
            }
            payload.push(self.named_payload()?);
        }
        Ok(payload)
    }

    fn named_payload(&mut self) -> Result<NamedPayload, SyntaxError> {
        let start = self.peek().span.start;
        let name = self.expect_ident("a payload field name")?;
        self.expect_punct(Punct::Colon)?;
        let ty = self.type_expr()?;
        Ok(NamedPayload {
            span: Span::new(start, ty.span().end),
            name,
            ty,
        })
    }

    // ----------------------------------------------------------------------
    // 5. SECURITY DECLARATION
    // ----------------------------------------------------------------------

    /// `security_decl = "security" , identifier , "do" , { security_clause } ,
    ///                  "end" ;`
    fn security_decl(&mut self, docs: Vec<String>) -> Result<SecurityDecl, SyntaxError> {
        let start = self.peek().span.start;
        self.expect_keyword(Keyword::Security)?;
        let name = self.expect_ident("a security policy name")?;
        self.expect_keyword(Keyword::Do)?;

        let mut clauses = Vec::new();
        while !self.at_keyword(Keyword::End) {
            if self.at_eof() {
                let token = self.peek().clone();
                return Err(self.error(
                    SyntaxErrorCode::MissingToken,
                    "expected `end` to close the security block, found end of file",
                    token.span,
                ));
            }
            clauses.push(self.security_clause()?);
        }
        let end = self.expect_keyword(Keyword::End)?;
        Ok(SecurityDecl {
            span: Span::new(start, end.end),
            name,
            clauses,
            docs,
        })
    }

    /// `security_clause = default_clause | permission_clause ;`
    fn security_clause(&mut self) -> Result<SecurityClause, SyntaxError> {
        if self.at_keyword(Keyword::Default) {
            return self.default_clause();
        }
        if self.at_keyword(Keyword::Allow) || self.at_keyword(Keyword::Deny) {
            return self.permission_clause();
        }
        Err(self.unexpected("a security clause (`default`, `allow` or `deny`)"))
    }

    /// `default_clause = "default" , ( "allow" | "deny" ) , ";" ;`
    fn default_clause(&mut self) -> Result<SecurityClause, SyntaxError> {
        let start = self.advance().span.start;
        let decision = if self.accept_keyword(Keyword::Allow) {
            DefaultDecision::Allow
        } else if self.accept_keyword(Keyword::Deny) {
            DefaultDecision::Deny
        } else {
            let token = self.peek().clone();
            return Err(self.error(
                SyntaxErrorCode::MissingToken,
                format!(
                    "expected `allow` or `deny` after `default`, found {}",
                    describe(&token)
                ),
                token.span,
            ));
        };
        let end = self.expect_semicolon();
        Ok(SecurityClause::Default {
            span: Span::new(start, end.end),
            decision,
        })
    }

    /// `permission_clause = ( "allow" | "deny" ) , capability_path ,
    ///                     { capability_param } , ";" ;`
    fn permission_clause(&mut self) -> Result<SecurityClause, SyntaxError> {
        let start = self.peek().span.start;
        let decision = if self.accept_keyword(Keyword::Allow) {
            PermissionDecision::Allow
        } else {
            self.expect_keyword(Keyword::Deny)?;
            PermissionDecision::Deny
        };
        let path = self.capability_path()?;
        let mut params = Vec::new();
        while self.at_ident() {
            params.push(self.capability_param()?);
        }
        let end = self.expect_semicolon();
        Ok(SecurityClause::Permission {
            span: Span::new(start, end.end),
            decision,
            path,
            params,
        })
    }

    /// `capability_path = identifier , { "." , identifier } ;`
    fn capability_path(&mut self) -> Result<Vec<Ident>, SyntaxError> {
        let mut path = vec![self.expect_ident("a capability name")?];
        while self.accept_punct(Punct::Dot) {
            path.push(self.expect_ident("a capability name")?);
        }
        Ok(path)
    }

    /// `capability_param = identifier , literal ;`
    fn capability_param(&mut self) -> Result<CapabilityParam, SyntaxError> {
        let start = self.peek().span.start;
        let name = self.expect_ident("a capability parameter name")?;
        let value = self.literal()?;
        Ok(CapabilityParam {
            span: Span::new(start, value.span().end),
            name,
            value,
        })
    }

    /// `literal = int_literal | float_literal | text_literal |
    ///            char_literal | bool_literal | none_literal ;`
    ///
    /// The numeric and textual forms are produced by the lexer as single
    /// tokens; the boolean and absent forms are keywords.
    fn literal(&mut self) -> Result<Literal, SyntaxError> {        let token = self.peek().clone();
        match token.kind {
            TokenKind::IntLit => {
                self.advance();
                Ok(Literal::Int {
                    span: token.span,
                    value: token.text,
                })
            }
            TokenKind::FloatLit => {
                self.advance();
                Ok(Literal::Float {
                    span: token.span,
                    value: token.text,
                })
            }
            TokenKind::TextLit => {
                self.advance();
                Ok(Literal::Text {
                    span: token.span,
                    value: decode_text(&token.text),
                })
            }
            TokenKind::CharLit => {
                self.advance();
                Ok(Literal::Char {
                    span: token.span,
                    value: decode_char(&token.text),
                })
            }
            TokenKind::Keyword(Keyword::True) | TokenKind::Keyword(Keyword::False) => {
                self.bool_literal()
            }
            TokenKind::Keyword(Keyword::None) => self.none_literal(),
            _ => Err(self.error_help(
                SyntaxErrorCode::InvalidLiteral,
                format!(
                    "expected a literal, found {} — capability parameter values are \
                     literals only (D78)",
                    describe(&token)
                ),
                token.span,
                "D78: security policy constraints stay literal-only for 1.0; richer \
                 constraints need a policy grammar",
            )),
        }
    }

    /// `bool_literal = "true" | "false" ;`
    fn bool_literal(&mut self) -> Result<Literal, SyntaxError> {
        let token = self.peek().clone();
        let value = match token.kind {
            TokenKind::Keyword(Keyword::True) => true,
            TokenKind::Keyword(Keyword::False) => false,
            _ => {
                return Err(self.error(
                    SyntaxErrorCode::InvalidLiteral,
                    format!("expected `true` or `false`, found {}", describe(&token)),
                    token.span,
                ))
            }
        };
        self.advance();
        Ok(Literal::Bool {
            span: token.span,
            value,
        })
    }

    /// `none_literal = "none" ;`
    fn none_literal(&mut self) -> Result<Literal, SyntaxError> {
        let token = self.peek().clone();
        if token.kind != TokenKind::Keyword(Keyword::None) {
            return Err(self.error(
                SyntaxErrorCode::InvalidLiteral,
                format!("expected `none`, found {}", describe(&token)),
                token.span,
            ));
        }
        self.advance();
        Ok(Literal::None { span: token.span })
    }

    /// `foreign_decl = "foreign" , "fn" , identifier , "(" , [ param_list ] , ")" ,
    ///                 [ "->" , type_expr ] , [ "from" , text_literal ] , ";" ;`
    fn foreign_decl(&mut self, docs: Vec<String>) -> Result<ForeignDecl, SyntaxError> {
        let start = self.peek().span.start;
        self.expect_keyword(Keyword::Foreign)?;
        self.expect_keyword(Keyword::Fn)?;
        let name = self.expect_ident("a foreign function name")?;
        let params = self.param_list()?;
        let return_type = if self.accept_op(Op::Arrow) {
            Some(self.type_expr()?)
        } else {
            None
        };
        let library = if self.accept_keyword(Keyword::From) {
            let token = self.peek().clone();
            if token.kind != TokenKind::TextLit {
                return Err(self.error(
                    SyntaxErrorCode::InvalidLiteral,
                    format!(
                        "expected a string literal after `from`, found {}",
                        describe(&token)
                    ),
                    token.span,
                ));
            }
            self.advance();
            Some(decode_text(&token.text))
        } else {
            None
        };
        let end = self.expect_semicolon();
        Ok(ForeignDecl {
            span: Span::new(start, end.end),
            name,
            params,
            return_type,
            library,
            docs,
        })
    }

    // ----------------------------------------------------------------------
    // 6. STATEMENTS
    // ----------------------------------------------------------------------

    /// `{ statement }` — the body of every block.
    ///
    /// `stop_at_otherwise` is set inside a `when` chain: the chain's
    /// `otherwise` branch belongs to the chain, not to the enclosing block
    /// (D3's single-`end` rule).
    fn statement_seq(&mut self, stop_at_otherwise: bool) -> Result<Vec<Stmt>, SyntaxError> {
        let mut statements = Vec::new();
        loop {
            if self.at_keyword(Keyword::End) || self.at_eof() {
                break;
            }
            if stop_at_otherwise && self.at_keyword(Keyword::Otherwise) {
                break;
            }
            let before = self.index;
            match self.statement() {
                Ok(statement) => statements.push(statement),
                Err(_) => {
                    self.synchronize_statement();
                    if self.index == before {
                        self.advance();
                    }
                }
            }
        }
        Ok(statements)
    }

    /// `statement = local_var_decl | local_const_decl | assignment |
    ///              expression_statement | give_statement | stop_statement |
    ///              next_statement | when_statement | while_statement |
    ///              loop_statement | for_statement | each_statement |
    ///              defer_statement | arena_statement | block_statement |
    ///              unsafe_block ;`
    fn statement(&mut self) -> Result<Stmt, SyntaxError> {
        match self.peek().kind {
            TokenKind::Keyword(Keyword::Var) => Ok(Stmt::LocalVar(self.local_var_decl()?)),
            TokenKind::Keyword(Keyword::Const) => Ok(Stmt::LocalConst(self.local_const_decl()?)),
            TokenKind::Keyword(Keyword::Give) => self.give_statement(),
            TokenKind::Keyword(Keyword::Stop) => self.stop_statement(),
            TokenKind::Keyword(Keyword::Next) => self.next_statement(),
            TokenKind::Keyword(Keyword::When) => self.when_statement(),
            TokenKind::Keyword(Keyword::While) => self.while_statement(),
            TokenKind::Keyword(Keyword::Loop) => self.loop_statement(),
            TokenKind::Keyword(Keyword::For) => self.for_statement(),
            TokenKind::Keyword(Keyword::Each) => self.each_statement(),
            TokenKind::Keyword(Keyword::Do) => Ok(Stmt::Block(self.block_statement()?)),
            TokenKind::Keyword(Keyword::Unsafe) => Ok(Stmt::Unsafe(self.unsafe_block()?)),
            TokenKind::Keyword(Keyword::Defer) => Ok(Stmt::Defer(self.defer_statement()?)),
            TokenKind::Keyword(Keyword::Arena) => Ok(Stmt::Arena(self.arena_statement()?)),
            _ => self.expression_or_assignment(),
        }
    }

    /// `stop_statement = "stop" , ";" ;`
    fn stop_statement(&mut self) -> Result<Stmt, SyntaxError> {
        let start = self.advance().span.start;
        self.expect_semicolon();
        Ok(Stmt::Stop(Span::new(start, self.previous_span().end)))
    }

    /// `next_statement = "next" , ";" ;`
    fn next_statement(&mut self) -> Result<Stmt, SyntaxError> {
        let start = self.advance().span.start;
        self.expect_semicolon();
        Ok(Stmt::Next(Span::new(start, self.previous_span().end)))
    }

    /// The span of the token before the current one.
    fn previous_span(&self) -> Span {
        if self.index == 0 {
            self.peek().span
        } else {
            self.tokens[self.index - 1].span
        }
    }

    /// `local_var_decl = "var" , identifier , [ ":" , type_expr ] ,
    ///                   ":=" , expression , ";" ;`
    /// `local_const_decl = "const" , identifier , [ ":" , type_expr ] ,
    ///                     ":=" , expression , ";" ;`
    /// `local_var_decl = "var" , identifier , [ ":" , type_expr ] ,
    ///                   ":=" , expression , ";" ;`
    fn local_var_decl(&mut self) -> Result<LocalBinding, SyntaxError> {
        let start = self.peek().span.start;
        self.expect_keyword(Keyword::Var)?;
        self.local_binding_body(start)
    }

    /// `local_const_decl = "const" , identifier , [ ":" , type_expr ] ,
    ///                     ":=" , expression , ";" ;`
    fn local_const_decl(&mut self) -> Result<LocalBinding, SyntaxError> {
        let start = self.peek().span.start;
        self.expect_keyword(Keyword::Const)?;
        self.local_binding_body(start)
    }

    /// The tail shared by `local_var_decl` and `local_const_decl`.
    fn local_binding_body(&mut self, start: tds_lexer::Location) -> Result<LocalBinding, SyntaxError> {
        let name = self.expect_ident("a binding name")?;
        let ty = if self.accept_punct(Punct::Colon) {
            Some(self.type_expr()?)
        } else {
            None
        };
        self.expect_op(Op::Declare)?;
        let init = self.expression()?;
        let end = self.expect_semicolon();
        Ok(LocalBinding {
            span: Span::new(start, end.end),
            name,
            ty,
            init,
        })
    }

    /// `give_statement = "give" , [ expression ] , ";" ;`
    fn give_statement(&mut self) -> Result<Stmt, SyntaxError> {
        let start = self.advance().span.start;
        let value = if self.at_punct(Punct::Semicolon) {
            None
        } else {
            Some(self.expression()?)
        };
        let end = self.expect_semicolon();
        Ok(Stmt::Give(GiveStmt {
            span: Span::new(start, end.end),
            value,
        }))
    }

    /// `block_statement = "do" , { statement } , "end" ;`
    fn block_statement(&mut self) -> Result<Block, SyntaxError> {
        let start = self.peek().span.start;
        self.expect_keyword(Keyword::Do)?;
        let statements = self.statement_seq(false)?;
        let end = self.expect_keyword(Keyword::End)?;
        Ok(Block {
            span: Span::new(start, end.end),
            statements,
        })
    }

    /// `unsafe_block = "unsafe" , "do" , { statement } , "end" ;`
    fn unsafe_block(&mut self) -> Result<Block, SyntaxError> {
        let start = self.peek().span.start;
        self.expect_keyword(Keyword::Unsafe)?;
        self.expect_keyword(Keyword::Do)?;
        let statements = self.statement_seq(false)?;
        let end = self.expect_keyword(Keyword::End)?;
        Ok(Block {
            span: Span::new(start, end.end),
            statements,
        })
    }

    /// `defer_statement = "defer" , "do" , { statement } , "end" ;`
    fn defer_statement(&mut self) -> Result<Block, SyntaxError> {
        let start = self.peek().span.start;
        self.expect_keyword(Keyword::Defer)?;
        self.expect_keyword(Keyword::Do)?;
        let statements = self.statement_seq(false)?;
        let end = self.expect_keyword(Keyword::End)?;
        Ok(Block {
            span: Span::new(start, end.end),
            statements,
        })
    }

    /// `arena_statement = "arena" , "do" , { statement } , "end" ;`
    fn arena_statement(&mut self) -> Result<Block, SyntaxError> {
        let start = self.peek().span.start;
        self.expect_keyword(Keyword::Arena)?;
        self.expect_keyword(Keyword::Do)?;
        let statements = self.statement_seq(false)?;
        let end = self.expect_keyword(Keyword::End)?;
        Ok(Block {
            span: Span::new(start, end.end),
            statements,
        })
    }

    /// `when_statement = "when" , expression , "do" , { statement } ,
    ///                   [ "otherwise" , when_clause ] , "end" ;`
    fn when_statement(&mut self) -> Result<Stmt, SyntaxError> {
        let start = self.peek().span.start;
        self.expect_keyword(Keyword::When)?;
        let condition = self.condition_expression()?;
        self.expect_keyword(Keyword::Do)?;
        let body = self.statement_seq(true)?;
        let mut clauses = vec![WhenClause {
            span: Span::new(start, self.previous_span().end),
            condition,
            body: Block {
                span: Span::new(start, self.previous_span().end),
                statements: body,
            },
        }];

        let mut otherwise = None;
        if self.accept_keyword(Keyword::Otherwise) {
            let (clause, block) = self.when_clause()?;
            clauses.extend(clause);
            otherwise = block;
        }

        let end = self.expect_keyword(Keyword::End)?;
        Ok(Stmt::When(WhenStmt {
            span: Span::new(start, end.end),
            clauses,
            otherwise,
        }))
    }

    /// `when_clause = "do" , { statement } |
    ///              "when" , expression , "do" , { statement } ,
    ///              [ "otherwise" , when_clause ] ;`
    fn when_clause(&mut self) -> Result<(Vec<WhenClause>, Option<Block>), SyntaxError> {
        if self.accept_keyword(Keyword::Do) {
            let start = self.previous_span().start;
            let statements = self.statement_seq(true)?;
            return Ok((
                Vec::new(),
                Some(Block {
                    span: Span::new(start, self.previous_span().end),
                    statements,
                }),
            ));
        }
        if self.accept_keyword(Keyword::When) {
            let start = self.previous_span().start;
            let condition = self.expression()?;
            self.expect_keyword(Keyword::Do)?;
            let statements = self.statement_seq(true)?;
            let clause = WhenClause {
                span: Span::new(start, self.previous_span().end),
                condition,
                body: Block {
                    span: Span::new(start, self.previous_span().end),
                    statements,
                },
            };
            let mut clauses = vec![clause];
            let mut otherwise = None;
            if self.accept_keyword(Keyword::Otherwise) {
                let (more, block) = self.when_clause()?;
                clauses.extend(more);
                otherwise = block;
            }
            return Ok((clauses, otherwise));
        }
        Err(self.unexpected("`do` or `when` after `otherwise`"))
    }

    /// `while_statement = "while" , expression , "do" , { statement } , "end" ;`
    fn while_statement(&mut self) -> Result<Stmt, SyntaxError> {
        let start = self.peek().span.start;
        self.expect_keyword(Keyword::While)?;
        let condition = self.condition_expression()?;
        self.expect_keyword(Keyword::Do)?;
        let statements = self.statement_seq(false)?;
        let end = self.expect_keyword(Keyword::End)?;
        Ok(Stmt::While(WhileStmt {
            span: Span::new(start, end.end),
            condition,
            body: Block {
                span: Span::new(start, end.end),
                statements,
            },
        }))
    }

    /// `loop_statement = "loop" , "do" , { statement } , "end" ;`
    fn loop_statement(&mut self) -> Result<Stmt, SyntaxError> {
        let start = self.peek().span.start;
        self.expect_keyword(Keyword::Loop)?;
        self.expect_keyword(Keyword::Do)?;
        let statements = self.statement_seq(false)?;
        let end = self.expect_keyword(Keyword::End)?;
        Ok(Stmt::Loop(LoopStmt {
            span: Span::new(start, end.end),
            body: Block {
                span: Span::new(start, end.end),
                statements,
            },
        }))
    }

    /// `for_statement = "for" , identifier , "in" , expression , "do" ,
    ///                 { statement } , "end" ;`
    fn for_statement(&mut self) -> Result<Stmt, SyntaxError> {
        let start = self.peek().span.start;
        self.expect_keyword(Keyword::For)?;
        let binding = self.expect_ident("a loop variable")?;
        self.expect_keyword(Keyword::In)?;
        let iterable = self.condition_expression()?;
        self.expect_keyword(Keyword::Do)?;
        let statements = self.statement_seq(false)?;
        let end = self.expect_keyword(Keyword::End)?;
        Ok(Stmt::For(ForStmt {
            span: Span::new(start, end.end),
            binding,
            iterable,
            body: Block {
                span: Span::new(start, end.end),
                statements,
            },
        }))
    }

    /// `each_statement = "each" , identifier , "in" , expression , "do" ,
    ///                 { statement } , "end" ;`
    fn each_statement(&mut self) -> Result<Stmt, SyntaxError> {
        let start = self.peek().span.start;
        self.expect_keyword(Keyword::Each)?;
        let binding = self.expect_ident("a loop variable")?;
        self.expect_keyword(Keyword::In)?;
        let iterable = self.condition_expression()?;
        self.expect_keyword(Keyword::Do)?;
        let statements = self.statement_seq(false)?;
        let end = self.expect_keyword(Keyword::End)?;
        Ok(Stmt::Each(EachStmt {
            span: Span::new(start, end.end),
            binding,
            iterable,
            body: Block {
                span: Span::new(start, end.end),
                statements,
            },
        }))
    }

    /// Assignment or expression statement — they share a prefix (D1).
    ///
    /// The shared prefix is read once (a postfix expression); the next token
    /// decides which production this is. Both productions then have their own
    /// function.
    fn expression_or_assignment(&mut self) -> Result<Stmt, SyntaxError> {
        let expr = self.expression()?;

        if self.peek_assign_op().is_some() {
            self.assignment(expr)
        } else {
            self.expression_statement(expr)
        }
    }

    /// `assignment = lvalue , assign_op , expression , ";" ;`
    ///
    /// The left-hand side has already been read by the shared prefix; it must
    /// be a syntactically valid `lvalue` (D1).
    fn assignment(&mut self, target: Expr) -> Result<Stmt, SyntaxError> {
        let target_span = target.span();
        if !self.lvalue(&target) {
            return Err(self.error(
                SyntaxErrorCode::InvalidAssignmentTarget,
                "the left side of an assignment must be a binding, a field or an \
                 element access (D1)",
                target_span,
            ));
        }
        let op = self.assign_op()?;
        let value = self.expression()?;
        let end = self.expect_semicolon();
        Ok(Stmt::Assign(AssignStmt {
            span: Span::new(target_span.start, end.end),
            op,
            target,
            value,
        }))
    }

    /// `expression_statement = expression , ";" ;`
    fn expression_statement(&mut self, expr: Expr) -> Result<Stmt, SyntaxError> {
        let end = self.expect_semicolon();
        Ok(Stmt::Expr(ExprStmt {
            span: Span::new(expr.span().start, end.end),
            expr,
        }))
    }

    /// `lvalue = identifier , { member_or_index } ;`
    ///
    /// An lvalue is checked *after* it has been read, because the shared
    /// prefix of `assignment` and `expression_statement` is a postfix
    /// expression — the grammar cannot tell them apart until the assign
    /// operator is seen.
    fn lvalue(&self, expr: &Expr) -> bool {
        is_lvalue(expr)
    }

    /// `assign_op = "=" | "+=" | "-=" | "*=" | "/=" | "%=" ;`
    fn assign_op(&mut self) -> Result<AssignOp, SyntaxError> {
        let Some(op) = self.peek_assign_op() else {
            let token = self.peek().clone();
            return Err(self.error(
                SyntaxErrorCode::MissingToken,
                format!("expected an assignment operator, found {}", describe(&token)),
                token.span,
            ));
        };
        self.advance();
        Ok(op)
    }

    fn peek_assign_op(&self) -> Option<AssignOp> {
        match self.peek().kind {
            TokenKind::Operator(Op::Assign) => Some(AssignOp::Assign),
            TokenKind::Operator(Op::PlusAssign) => Some(AssignOp::Add),
            TokenKind::Operator(Op::MinusAssign) => Some(AssignOp::Sub),
            TokenKind::Operator(Op::StarAssign) => Some(AssignOp::Mul),
            TokenKind::Operator(Op::SlashAssign) => Some(AssignOp::Div),
            TokenKind::Operator(Op::PercentAssign) => Some(AssignOp::Rem),
            _ => None,
        }
    }

    // ----------------------------------------------------------------------
    // 7. EXPRESSIONS
    // ----------------------------------------------------------------------

    /// `expression = or_expr ;`
    fn expression(&mut self) -> Result<Expr, SyntaxError> {
        self.or_expr()
    }

    /// `or_expr = and_expr , { "or" , and_expr } ;`
    fn or_expr(&mut self) -> Result<Expr, SyntaxError> {
        let mut left = self.and_expr()?;
        while self.at_keyword(Keyword::Or) {
            self.advance();
            let right = self.and_expr()?;
            left = binary(left, BinaryOp::Or, right);
        }
        Ok(left)
    }

    /// `and_expr = comparison , { "and" , comparison } ;`
    fn and_expr(&mut self) -> Result<Expr, SyntaxError> {
        let mut left = self.comparison()?;
        while self.at_keyword(Keyword::And) {
            self.advance();
            let right = self.comparison()?;
            left = binary(left, BinaryOp::And, right);
        }
        Ok(left)
    }

    /// `comparison = range_expr , [ compare_op , range_expr ] ;`
    ///
    /// Comparison is **non-associative** (D4): `a < b < c` is rejected.
    fn comparison(&mut self) -> Result<Expr, SyntaxError> {
        let left = self.range_expr()?;
        if self.peek_compare_op().is_none() {
            return Ok(left);
        }
        let op = self.compare_op()?;
        let right = self.range_expr()?;
        if self.peek_compare_op().is_some() {
            let token = self.peek().clone();
            return Err(self.error_help(
                SyntaxErrorCode::NonAssociativeChain,
                "comparison operators are non-associative; parenthesize the comparison (D4)",
                token.span,
                "`a < b < c` has no safe reading — write `(a < b) < c` if that is what you mean",
            ));
        }
        Ok(binary(left, op, right))
    }

    /// `compare_op = "==" | "!=" | "<" | "<=" | ">" | ">=" | "in" ;`
    fn compare_op(&mut self) -> Result<BinaryOp, SyntaxError> {
        let Some(op) = self.peek_compare_op() else {
            let token = self.peek().clone();
            return Err(self.error(
                SyntaxErrorCode::MissingToken,
                format!("expected a comparison operator, found {}", describe(&token)),
                token.span,
            ));
        };
        self.advance();
        Ok(op)
    }

    fn peek_compare_op(&self) -> Option<BinaryOp> {
        match self.peek().kind {
            TokenKind::Operator(Op::EqEq) => Some(BinaryOp::Eq),
            TokenKind::Operator(Op::NotEq) => Some(BinaryOp::NotEq),
            TokenKind::Operator(Op::Lt) => Some(BinaryOp::Lt),
            TokenKind::Operator(Op::LtEq) => Some(BinaryOp::LtEq),
            TokenKind::Operator(Op::Gt) => Some(BinaryOp::Gt),
            TokenKind::Operator(Op::GtEq) => Some(BinaryOp::GtEq),
            TokenKind::Keyword(Keyword::In) => Some(BinaryOp::In),
            _ => None,
        }
    }

    /// `range_expr = bit_or_expr , [ range_op , bit_or_expr ] ;`
    ///
    /// Range is **non-associative** (D4).
    fn range_expr(&mut self) -> Result<Expr, SyntaxError> {
        let left = self.bit_or_expr()?;
        if self.peek_range_op().is_none() {
            return Ok(left);
        }
        let op = self.range_op()?;
        let right = self.bit_or_expr()?;
        if self.peek_range_op().is_some() {
            let token = self.peek().clone();
            return Err(self.error(
                SyntaxErrorCode::NonAssociativeChain,
                "range operators are non-associative; parenthesize the range (D4)",
                token.span,
            ));
        }
        Ok(binary(left, op, right))
    }

    /// `range_op = ".." | "..=" ;`
    fn range_op(&mut self) -> Result<BinaryOp, SyntaxError> {
        let Some(op) = self.peek_range_op() else {
            let token = self.peek().clone();
            return Err(self.error(
                SyntaxErrorCode::MissingToken,
                format!("expected a range operator, found {}", describe(&token)),
                token.span,
            ));
        };
        self.advance();
        Ok(op)
    }

    fn peek_range_op(&self) -> Option<BinaryOp> {
        match self.peek().kind {
            TokenKind::Operator(Op::DotDot) => Some(BinaryOp::Range),
            TokenKind::Operator(Op::DotDotEq) => Some(BinaryOp::RangeInclusive),
            _ => None,
        }
    }

    /// `bit_or_expr = bit_xor_expr , { "|" , bit_xor_expr } ;`
    fn bit_or_expr(&mut self) -> Result<Expr, SyntaxError> {
        let mut left = self.bit_xor_expr()?;
        while self.at_op(Op::Pipe) {
            self.advance();
            let right = self.bit_xor_expr()?;
            left = binary(left, BinaryOp::BitOr, right);
        }
        Ok(left)
    }

    /// `bit_xor_expr = bit_and_expr , { "^" , bit_and_expr } ;`
    fn bit_xor_expr(&mut self) -> Result<Expr, SyntaxError> {
        let mut left = self.bit_and_expr()?;
        while self.at_op(Op::Caret) {
            self.advance();
            let right = self.bit_and_expr()?;
            left = binary(left, BinaryOp::BitXor, right);
        }
        Ok(left)
    }

    /// `bit_and_expr = shift_expr , { "&" , shift_expr } ;`
    fn bit_and_expr(&mut self) -> Result<Expr, SyntaxError> {
        let mut left = self.shift_expr()?;
        while self.at_op(Op::Amp) {
            self.advance();
            let right = self.shift_expr()?;
            left = binary(left, BinaryOp::BitAnd, right);
        }
        Ok(left)
    }

    /// `shift_expr = additive , { ( "<<" | ">>" ) , additive } ;`
    fn shift_expr(&mut self) -> Result<Expr, SyntaxError> {
        let mut left = self.additive()?;
        loop {
            let op = match self.peek().kind {
                TokenKind::Operator(Op::Shl) => BinaryOp::Shl,
                TokenKind::Operator(Op::Shr) => BinaryOp::Shr,
                _ => break,
            };
            self.advance();
            let right = self.additive()?;
            left = binary(left, op, right);
        }
        Ok(left)
    }

    /// `additive = multiplicative , { ( "+" | "-" ) , multiplicative } ;`
    fn additive(&mut self) -> Result<Expr, SyntaxError> {
        let mut left = self.multiplicative()?;
        loop {
            let op = match self.peek().kind {
                TokenKind::Operator(Op::Plus) => BinaryOp::Add,
                TokenKind::Operator(Op::Minus) => BinaryOp::Sub,
                _ => break,
            };
            self.advance();
            let right = self.multiplicative()?;
            left = binary(left, op, right);
        }
        Ok(left)
    }

    /// `multiplicative = unary_expr , { ( "*" | "/" | "%" ) , unary_expr } ;`
    fn multiplicative(&mut self) -> Result<Expr, SyntaxError> {
        let mut left = self.unary_expr()?;
        loop {
            let op = match self.peek().kind {
                TokenKind::Operator(Op::Star) => BinaryOp::Mul,
                TokenKind::Operator(Op::Slash) => BinaryOp::Div,
                TokenKind::Operator(Op::Percent) => BinaryOp::Rem,
                _ => break,
            };
            self.advance();
            let right = self.unary_expr()?;
            left = binary(left, op, right);
        }
        Ok(left)
    }

    /// `unary_expr = ( "-" | "not" ) , unary_expr | borrow_expr | cast_expr ;`
    fn unary_expr(&mut self) -> Result<Expr, SyntaxError> {
        if self.at_op(Op::Minus) {
            let op_span = self.advance().span;
            let operand = self.unary_expr()?;
            return Ok(Expr::Unary {
                span: Span::new(op_span.start, operand.span().end),
                op: UnaryOp::Neg,
                operand: Box::new(operand),
            });
        }
        if self.at_keyword(Keyword::Not) {
            let op_span = self.advance().span;
            let operand = self.unary_expr()?;
            return Ok(Expr::Unary {
                span: Span::new(op_span.start, operand.span().end),
                op: UnaryOp::Not,
                operand: Box::new(operand),
            });
        }
        if self.at_op(Op::Amp) {
            return self.borrow_expr();
        }
        self.cast_expr()
    }

    /// `borrow_expr = "&" , [ "mut" ] , postfix_expr ;`
    fn borrow_expr(&mut self) -> Result<Expr, SyntaxError> {
        let op_span = self.advance().span;
        let mutable = self.accept_keyword(Keyword::Mut);
        let operand = self.postfix_expr()?;
        Ok(Expr::Borrow {
            span: Span::new(op_span.start, operand.span().end),
            mutable,
            operand: Box::new(operand),
        })
    }

    /// `cast_expr = postfix_expr , { "as" , type_expr } ;`
    ///
    /// `as` binds tighter than the unary operators: `-x as Int64` is
    /// `-(x as Int64)`.
    fn cast_expr(&mut self) -> Result<Expr, SyntaxError> {
        let mut expr = self.postfix_expr()?;
        while self.at_keyword(Keyword::As) {
            self.advance();
            let ty = self.type_expr()?;
            expr = Expr::Cast {
                span: Span::new(expr.span().start, ty.span().end),
                expr: Box::new(expr),
                ty,
            };
        }
        Ok(expr)
    }

    /// `postfix_expr = primary_expr , { postfix_op } ;`
    fn postfix_expr(&mut self) -> Result<Expr, SyntaxError> {
        let mut expr = self.primary_expr()?;
        while self.starts_postfix_op() {
            expr = self.postfix_op(expr)?;
        }
        Ok(expr)
    }

    /// Whether the next token can begin a `postfix_op`.
    fn starts_postfix_op(&self) -> bool {
        self.at_punct(Punct::LParen)
            || self.at_punct(Punct::LBracket)
            || self.at_punct(Punct::Dot)
            || self.at_op(Op::Question)
    }

    /// `postfix_op = "(" , [ arg_list ] , ")"
    ///             | index_suffix
    ///             | "." , ( identifier | int_literal )
    ///             | "?" ;`
    ///
    /// The caller has already established that a postfix operator follows.
    fn postfix_op(&mut self, base: Expr) -> Result<Expr, SyntaxError> {
        if self.at_punct(Punct::LParen) {
            let start = base.span().start;
            self.advance();
            let mut args = Vec::new();
            if !self.at_punct(Punct::RParen) {
                args = self.arg_list()?;
            }
            let end = self.expect_punct(Punct::RParen)?;
            return Ok(Expr::Call {
                span: Span::new(start, end.end),
                callee: Box::new(base),
                args,
            });
        }
        if self.at_punct(Punct::LBracket) {
            return self.index_suffix(base);
        }
        if self.at_punct(Punct::Dot) {
            return self.member_or_index(base);
        }
        let op_span = self.advance().span;
        Ok(Expr::Propagate {
            span: Span::new(base.span().start, op_span.end),
            expr: Box::new(base),
        })
    }

    /// `index_suffix = "[" , expression , { "," , expression } , "]" ;`
    fn index_suffix(&mut self, base: Expr) -> Result<Expr, SyntaxError> {
        let start = base.span().start;
        self.advance();
        let mut indices = Vec::new();
        indices.push(self.expression()?);
        while self.accept_punct(Punct::Comma) {
            indices.push(self.expression()?);
        }
        let end = self.expect_punct(Punct::RBracket)?;
        Ok(Expr::Index {
            span: Span::new(start, end.end),
            base: Box::new(base),
            indices,
        })
    }

    /// `member_or_index = "." , ( identifier | int_literal ) | index_suffix ;`
    ///
    /// The index-suffix half of this production is reached through
    /// [`Parser::postfix_op`]; this function handles the `.` half.
    fn member_or_index(&mut self, base: Expr) -> Result<Expr, SyntaxError> {
        let start = base.span().start;
        self.advance();
        let token = self.peek().clone();
        let name_end = token.span.end;
        let name = match token.kind {
            TokenKind::Ident => {
                self.advance();
                MemberName::Ident(Ident::new(token.span, token.text))
            }
            TokenKind::IntLit => {
                self.advance();
                let index = token.text.replace('_', "").parse::<u64>().map_err(|_| {
                    self.error(
                        SyntaxErrorCode::UnexpectedToken,
                        format!("`{}` is not a valid tuple position", token.text),
                        token.span,
                    )
                })?;
                MemberName::TupleIndex(index)
            }
            _ => {
                return Err(self.error(
                    SyntaxErrorCode::MissingToken,
                    format!(
                        "expected a member name or a tuple position after `.`, found {}",
                        describe(&token)
                    ),
                    token.span,
                ))
            }
        };
        Ok(Expr::Member {
            span: Span::new(start, name_end),
            base: Box::new(base),
            name,
        })
    }

    /// `arg_list = argument , { "," , argument } , [ "," ] ;`
    fn arg_list(&mut self) -> Result<Vec<Argument>, SyntaxError> {
        let mut args = vec![self.argument()?];
        while self.accept_punct(Punct::Comma) {
            if self.at_punct(Punct::RParen) {
                break;
            }
            args.push(self.argument()?);
        }
        Ok(args)
    }

    /// `argument = [ identifier , ":" ] , expression ;`
    fn argument(&mut self) -> Result<Argument, SyntaxError> {
        let start = self.peek().span.start;
        let label = if self.at_ident() && self.peek_at(1).kind == TokenKind::Punct(Punct::Colon) {
            let ident = self.expect_ident("an argument label")?;
            self.expect_punct(Punct::Colon)?;
            Some(ident)
        } else {
            None
        };
        let value = self.expression()?;
        Ok(Argument {
            span: Span::new(start, value.span().end),
            label,
            value,
        })
    }

    /// `primary_expr = identifier | literal | unit_literal | tuple_expr |
    ///                 paren_expr | array_literal | fn_literal | when_expr |
    ///                 allocation_expr ;`
    fn primary_expr(&mut self) -> Result<Expr, SyntaxError> {
        let token = self.peek().clone();
        match token.kind {
            TokenKind::Ident => {
                self.advance();
                Ok(Expr::Ident(Ident::new(token.span, token.text)))
            }
            TokenKind::IntLit => {
                self.advance();
                Ok(Expr::IntLiteral {
                    span: token.span,
                    value: token.text,
                })
            }
            TokenKind::FloatLit => {
                self.advance();
                Ok(Expr::FloatLiteral {
                    span: token.span,
                    value: token.text,
                })
            }
            TokenKind::TextLit => {
                self.advance();
                Ok(Expr::TextLiteral {
                    span: token.span,
                    value: decode_text(&token.text),
                })
            }
            TokenKind::CharLit => {
                self.advance();
                Ok(Expr::CharLiteral {
                    span: token.span,
                    value: decode_char(&token.text),
                })
            }
            TokenKind::Keyword(Keyword::True) | TokenKind::Keyword(Keyword::False) => {
                Ok(self.bool_literal()?.into_expr())
            }
            TokenKind::Keyword(Keyword::None) => Ok(self.none_literal()?.into_expr()),
            TokenKind::Punct(Punct::LParen) => self.unit_literal_or_group(),
            TokenKind::Punct(Punct::LBracket) => self.array_literal(),
            TokenKind::Keyword(Keyword::Fn) => self.fn_literal(),
            TokenKind::Keyword(Keyword::When) => self.when_expr(),
            TokenKind::Keyword(Keyword::Managed) | TokenKind::Keyword(Keyword::Shared) => {
                self.allocation_expr()
            }
            _ => Err(self.unexpected_expression()),
        }
    }

    /// Report a token that cannot start an expression.
    ///
    /// A reserved keyword gets its own code and message: the user needs to
    /// know that the keyword is locked for future syntax, not merely that
    /// "an expression" was expected.
    fn unexpected_expression(&mut self) -> SyntaxError {
        let token = self.peek().clone();
        if let TokenKind::Keyword(keyword) = token.kind {
            if keyword.is_reserved() {
                return self.error_help(
                    SyntaxErrorCode::KeywordAsIdentifier,
                    format!(
                        "the reserved keyword `{}` cannot be used here — it has no production \
                         in the grammar",
                        keyword.as_str()
                    ),
                    token.span,
                    "reserved keywords are locked so that future syntax cannot break user \
                     code; `match` is reserved but pattern matching is not adopted for 1.0 \
                     (D84)",
                );
            }
        }
        self.unexpected("an expression")
    }

    /// `when_expr = "when" , expression , "do" , expression ,
    ///              "otherwise" , when_expr_tail , "end" ;`
    ///
    /// D31: in expression position `otherwise` is **mandatory** (totality).
    fn when_expr(&mut self) -> Result<Expr, SyntaxError> {
        let start = self.peek().span.start;
        self.expect_keyword(Keyword::When)?;
        let condition = self.condition_expression()?;
        self.expect_keyword(Keyword::Do)?;
        let value = self.expression()?;
        let mut branches = vec![WhenExprBranch {
            span: Span::new(start, value.span().end),
            condition: Some(condition),
            value,
        }];

        self.expect_keyword(Keyword::Otherwise)?;
        let tail = self.when_expr_tail()?;
        branches.extend(tail);

        let end = self.expect_keyword(Keyword::End)?;
        Ok(Expr::When(WhenExpr {
            span: Span::new(start, end.end),
            branches,
        }))
    }

    /// `when_expr_tail = "do" , expression |
    ///                 "when" , expression , "do" , expression ,
    ///                 [ "otherwise" , when_expr_tail ] ;`
    fn when_expr_tail(&mut self) -> Result<Vec<WhenExprBranch>, SyntaxError> {
        if self.accept_keyword(Keyword::Do) {
            let start = self.previous_span().start;
            let value = self.expression()?;
            return Ok(vec![WhenExprBranch {
                span: Span::new(start, value.span().end),
                condition: None,
                value,
            }]);
        }
        if self.accept_keyword(Keyword::When) {
            let start = self.previous_span().start;
            let condition = self.condition_expression()?;
            self.expect_keyword(Keyword::Do)?;
            let value = self.expression()?;
            let mut branches = vec![WhenExprBranch {
                span: Span::new(start, value.span().end),
                condition: Some(condition),
                value,
            }];
            if self.accept_keyword(Keyword::Otherwise) {
                branches.extend(self.when_expr_tail()?);
            }
            return Ok(branches);
        }
        Err(self.unexpected("`do` or `when` after `otherwise`"))
    }

    /// `array_literal = "[" , [ expression , { "," , expression } , [ "," ] ] , "]" ;`
    fn array_literal(&mut self) -> Result<Expr, SyntaxError> {
        let start = self.peek().span.start;
        self.expect_punct(Punct::LBracket)?;
        let mut elements = Vec::new();
        if !self.at_punct(Punct::RBracket) {
            elements.push(self.expression()?);
            while self.accept_punct(Punct::Comma) {
                if self.at_punct(Punct::RBracket) {
                    break;
                }
                elements.push(self.expression()?);
            }
        }
        let end = self.expect_punct(Punct::RBracket)?;
        Ok(Expr::Array {
            span: Span::new(start, end.end),
            elements,
        })
    }

    /// `fn_literal = "fn" , "(" , [ param_list ] , ")" ,
    ///              [ "->" , type_expr ] , [ effect_list ] , fn_body ;`
    fn fn_literal(&mut self) -> Result<Expr, SyntaxError> {
        let start = self.peek().span.start;
        self.expect_keyword(Keyword::Fn)?;
        let params = self.param_list()?;
        let return_type = if self.accept_op(Op::Arrow) {
            Some(self.type_expr()?)
        } else {
            None
        };
        let effects = self.effect_list()?;
        let body = self.fn_body()?;
        Ok(Expr::FnLiteral(FnLiteral {
            span: Span::new(start, body.span.end),
            params,
            return_type,
            effects,
            body,
        }))
    }

    /// `allocation_expr = ( "managed" | "shared" ) , identifier , { postfix_op } ;`
    fn allocation_expr(&mut self) -> Result<Expr, SyntaxError> {
        let start = self.peek().span.start;
        let tier = if self.accept_keyword(Keyword::Managed) {
            AllocationTier::Managed
        } else {
            self.expect_keyword(Keyword::Shared)?;
            AllocationTier::Shared
        };
        let name = self.expect_ident("an allocation target")?;
        let mut target = Expr::Ident(name);
        // The target may carry postfix operators — in practice a constructor
        // call: `shared Node(value: 1)`.
        loop {
            if self.at_punct(Punct::LParen) {
                let call_start = target.span().start;
                self.advance();
                let mut args = Vec::new();
                if !self.at_punct(Punct::RParen) {
                    args = self.arg_list()?;
                }
                let end = self.expect_punct(Punct::RParen)?;
                target = Expr::Call {
                    span: Span::new(call_start, end.end),
                    callee: Box::new(target),
                    args,
                };
                continue;
            }
            if self.at_punct(Punct::LBracket) {
                let index_start = target.span().start;
                self.advance();
                let mut indices = vec![self.expression()?];
                while self.accept_punct(Punct::Comma) {
                    indices.push(self.expression()?);
                }
                let end = self.expect_punct(Punct::RBracket)?;
                target = Expr::Index {
                    span: Span::new(index_start, end.end),
                    base: Box::new(target),
                    indices,
                };
                continue;
            }
            break;
        }
        Ok(Expr::Allocation {
            span: Span::new(start, target.span().end),
            tier,
            target: Box::new(target),
        })
    }

    /// `paren_expr = "(" , expression , ")" ;`
    /// `tuple_expr = "(" , expression , "," , expression , … , ")" ;`
    /// `unit_literal = "(" , ")" ;`
    ///
    /// The three productions share the opening `(`, so the decision is made
    /// after the first element has been read.
    fn unit_literal_or_group(&mut self) -> Result<Expr, SyntaxError> {
        let start = self.peek().span.start;
        self.expect_punct(Punct::LParen)?;
        if self.accept_punct(Punct::RParen) {
            return self.unit_literal(start);
        }
        let first = self.expression()?;
        if self.accept_punct(Punct::Comma) {
            return self.tuple_expr(start, first);
        }
        self.paren_expr(start, first)
    }

    /// `unit_literal = "(" , ")" ;`
    ///
    /// The opening `(` has already been consumed by the shared prefix.
    fn unit_literal(&mut self, start: tds_lexer::Location) -> Result<Expr, SyntaxError> {
        let end = self.previous_span();
        Ok(Expr::Unit {
            span: Span::new(start, end.end),
        })
    }

    /// `paren_expr = "(" , expression , ")" ;`
    ///
    /// The opening `(` and the expression have already been consumed by the
    /// shared prefix.
    fn paren_expr(&mut self, start: tds_lexer::Location, inner: Expr) -> Result<Expr, SyntaxError> {
        let end = self.expect_punct(Punct::RParen)?;
        Ok(Expr::Paren {
            span: Span::new(start, end.end),
            inner: Box::new(inner),
        })
    }

    /// `tuple_expr = "(" , expression , "," , expression , … , ")" ;`
    ///
    /// The opening `(` and the first element have already been consumed by
    /// the shared prefix.
    fn tuple_expr(&mut self, start: tds_lexer::Location, first: Expr) -> Result<Expr, SyntaxError> {
        let mut elements = vec![first];
        if !self.at_punct(Punct::RParen) {
            elements.push(self.expression()?);
        }
        while self.accept_punct(Punct::Comma) {
            if self.at_punct(Punct::RParen) {
                break;
            }
            elements.push(self.expression()?);
        }
        let end = self.expect_punct(Punct::RParen)?;
        Ok(Expr::Tuple {
            span: Span::new(start, end.end),
            elements,
        })
    }

    // ----------------------------------------------------------------------
    // 8. TYPE EXPRESSIONS
    // ----------------------------------------------------------------------

    /// `type_expr = type_atom ;`
    fn type_expr(&mut self) -> Result<TypeExpr, SyntaxError> {
        self.type_atom()
    }

    /// `type_atom = type_name | tuple_type | fn_type | paren_type ;`
    fn type_atom(&mut self) -> Result<TypeExpr, SyntaxError> {
        if self.at_keyword(Keyword::Fn) {
            return self.fn_type();
        }
        if self.at_punct(Punct::LParen) {
            return self.tuple_or_paren_type();
        }
        self.type_name()
    }

    /// `type_name = identifier , { "." , identifier } , [ type_args ] ;`
    fn type_name(&mut self) -> Result<TypeExpr, SyntaxError> {
        let start = self.peek().span.start;
        let mut path = vec![self.expect_ident("a type name")?];
        while self.accept_punct(Punct::Dot) {
            path.push(self.expect_ident("a type name")?);
        }
        let args = if self.at_punct(Punct::LBracket) {
            self.type_args()?
        } else {
            Vec::new()
        };
        Ok(TypeExpr::Named {
            span: Span::new(start, path.last().unwrap().span.end),
            path,
            args,
        })
    }

    /// `type_args = "[" , type_expr , { "," , type_expr } , [ "," ] , "]" ;`
    fn type_args(&mut self) -> Result<Vec<TypeExpr>, SyntaxError> {
        self.expect_punct(Punct::LBracket)?;
        let mut args = vec![self.type_expr()?];
        while self.accept_punct(Punct::Comma) {
            if self.at_punct(Punct::RBracket) {
                break;
            }
            args.push(self.type_expr()?);
        }
        self.expect_punct(Punct::RBracket)?;
        Ok(args)
    }

    /// `tuple_type = "(" , type_expr , "," , type_expr , … , ")" ;`
    /// `paren_type = "(" , type_expr , ")" ;`
    ///
    /// The two productions share the opening `(`, so the decision is made
    /// after the first element has been read.
    fn tuple_or_paren_type(&mut self) -> Result<TypeExpr, SyntaxError> {
        let start = self.peek().span.start;
        self.expect_punct(Punct::LParen)?;
        if self.at_punct(Punct::RParen) {
            let token = self.peek().clone();
            return Err(self.error(
                SyntaxErrorCode::InvalidLiteral,
                "`()` is not a type; the unit type is spelled `Void`",
                token.span,
            ));
        }
        let first = self.type_expr()?;
        if self.accept_punct(Punct::Comma) {
            return self.tuple_type(start, first);
        }
        self.paren_type(start, first)
    }

    /// `tuple_type = "(" , type_expr , "," , type_expr , … , ")" ;`
    ///
    /// The opening `(` and the first element have already been consumed by
    /// the shared prefix.
    fn tuple_type(
        &mut self,
        start: tds_lexer::Location,
        first: TypeExpr,
    ) -> Result<TypeExpr, SyntaxError> {
        let mut elements = vec![first];
        if !self.at_punct(Punct::RParen) {
            elements.push(self.type_expr()?);
        }
        while self.accept_punct(Punct::Comma) {
            if self.at_punct(Punct::RParen) {
                break;
            }
            elements.push(self.type_expr()?);
        }
        let end = self.expect_punct(Punct::RParen)?;
        Ok(TypeExpr::Tuple {
            span: Span::new(start, end.end),
            elements,
        })
    }

    /// `paren_type = "(" , type_expr , ")" ;`
    ///
    /// The opening `(` and the type have already been consumed by the shared
    /// prefix.
    fn paren_type(
        &mut self,
        start: tds_lexer::Location,
        inner: TypeExpr,
    ) -> Result<TypeExpr, SyntaxError> {
        let end = self.expect_punct(Punct::RParen)?;
        Ok(TypeExpr::Paren {
            span: Span::new(start, end.end),
            inner: Box::new(inner),
        })
    }

    /// `fn_type = "fn" , "(" , [ type_expr , { "," , type_expr } , [ "," ] ] ,
    ///             ")" , [ "->" , type_expr ] ;`
    fn fn_type(&mut self) -> Result<TypeExpr, SyntaxError> {
        let start = self.peek().span.start;
        self.expect_keyword(Keyword::Fn)?;
        self.expect_punct(Punct::LParen)?;
        let mut params = Vec::new();
        if !self.at_punct(Punct::RParen) {
            params.push(self.type_expr()?);
            while self.accept_punct(Punct::Comma) {
                if self.at_punct(Punct::RParen) {
                    break;
                }
                params.push(self.type_expr()?);
            }
        }
        self.expect_punct(Punct::RParen)?;
        let return_type = if self.accept_op(Op::Arrow) {
            Some(Box::new(self.type_expr()?))
        } else {
            None
        };
        Ok(TypeExpr::Fn {
            span: Span::new(start, self.previous_span().end),
            params,
            return_type,
        })
    }
}

// ---------------------------------------------------------------------------
// helpers
// ---------------------------------------------------------------------------

/// Build a binary expression node spanning from the left operand to the right.
fn binary(left: Expr, op: BinaryOp, right: Expr) -> Expr {
    let start = left.span().start;
    let end = right.span().end;
    Expr::Binary {
        span: Span::new(start, end),
        op,
        left: Box::new(left),
        right: Box::new(right),
    }
}

/// D1: an lvalue is `identifier { member_or_index }`.
pub fn is_lvalue(expr: &Expr) -> bool {
    match expr {
        Expr::Ident(_) => true,
        Expr::Member { base, .. } | Expr::Index { base, .. } => is_lvalue(base),
        _ => false,
    }
}

/// Describe a token for a diagnostic message.
fn describe(token: &Token) -> String {
    match token.kind {
        TokenKind::Eof => "end of file".to_string(),
        TokenKind::Ident => format!("identifier `{}`", token.text),
        TokenKind::Keyword(keyword) => format!("keyword `{}`", keyword.as_str()),
        TokenKind::IntLit => format!("integer `{}`", token.text),
        TokenKind::FloatLit => format!("float `{}`", token.text),
        TokenKind::TextLit => format!("text `{}`", token.text),
        TokenKind::CharLit => format!("character `{}`", token.text),
        TokenKind::DocComment => "a doc comment".to_string(),
        TokenKind::Operator(op) => format!("`{}`", op.as_str()),
        TokenKind::Punct(punct) => format!("`{}`", punct.as_str()),
    }
}

/// Decode a text literal token (including its quotes).
fn decode_text(raw: &str) -> String {
    tds_lexer::lexer::decode_text_literal(raw).unwrap_or_else(|_| raw.to_string())
}

/// Decode a character literal token (including its quotes).
fn decode_char(raw: &str) -> String {
    tds_lexer::lexer::decode_char_literal(raw).unwrap_or_else(|_| raw.to_string())
}
