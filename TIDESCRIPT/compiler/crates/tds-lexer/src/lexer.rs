//! The TideScript lexer.
//!
//! Implements `specification/SYNTAX.md` §8 (lexical rules) exactly:
//!
//! * identifiers `[A-Za-z_][A-Za-z0-9_]*`, ASCII only (D80);
//! * the frozen keyword registry (§2) — 42 active, 5 reserved;
//! * numeric literals: decimal, `0x`/`0b`/`0o` radixes, floats, `_`
//!   separators that must sit between two digits, and **no** type suffixes;
//! * text and character literals with the escape set of §8.5;
//! * comments: `//`, `///` (doc), and nested `/* … */`;
//! * operators and punctuation with maximal munch; no braces anywhere.

use crate::diagnostic::{Diagnostic, LexErrorCode};
use crate::keyword::Keyword;
use crate::span::{Location, Span};
use crate::token::{Op, Punct, Token, TokenKind};

/// The result of lexing a source file.
#[derive(Clone, Debug, Default)]
pub struct LexResult {
    pub tokens: Vec<Token>,
    pub diagnostics: Vec<Diagnostic>,
}

/// Lex a complete source file.
///
/// Lexical errors are collected (the lexer recovers at the next character) so
/// that one mistake does not hide the rest of the file.
pub fn lex(source: &str) -> LexResult {
    Lexer::new(source).run()
}

/// Two-character operators, matched before the one-character ones.
const TWO_CHAR_OPS: [(&str, Op); 15] = [
    ("..=", Op::DotDotEq),
    ("..", Op::DotDot),
    ("<<", Op::Shl),
    (">>", Op::Shr),
    ("<=", Op::LtEq),
    (">=", Op::GtEq),
    ("==", Op::EqEq),
    ("!=", Op::NotEq),
    ("->", Op::Arrow),
    (":=", Op::Declare),
    ("+=", Op::PlusAssign),
    ("-=", Op::MinusAssign),
    ("*=", Op::StarAssign),
    ("/=", Op::SlashAssign),
    ("%=", Op::PercentAssign),
];

const ONE_CHAR_OPS: [(&str, Op); 12] = [
    ("<", Op::Lt),
    (">", Op::Gt),
    ("=", Op::Assign),
    ("+", Op::Plus),
    ("-", Op::Minus),
    ("*", Op::Star),
    ("/", Op::Slash),
    ("%", Op::Percent),
    ("&", Op::Amp),
    ("|", Op::Pipe),
    ("^", Op::Caret),
    ("?", Op::Question),
];

const PUNCTS: [(&str, Punct); 8] = [
    ("(", Punct::LParen),
    (")", Punct::RParen),
    ("[", Punct::LBracket),
    ("]", Punct::RBracket),
    (";", Punct::Semicolon),
    (",", Punct::Comma),
    (".", Punct::Dot),
    (":", Punct::Colon),
];

struct Lexer<'a> {
    src: &'a str,
    pos: usize,
    line: u32,
    col: u32,
}

impl<'a> Lexer<'a> {
    fn new(src: &'a str) -> Self {
        let mut lexer = Lexer {
            src,
            pos: 0,
            line: 1,
            col: 1,
        };
        // A shebang line is allowed only at the very start of a file
        // (`GRAMMAR.ebnf`: `unit_file = [ shebang ] , …`). It is trivia, not
        // a token: the script interpreter line is not part of the program.
        if lexer.src.starts_with("#!") {
            while let Some(c) = lexer.peek() {
                lexer.bump();
                if c == '\n' {
                    break;
                }
            }
        }
        lexer
    }

    // ---- character helpers -------------------------------------------

    fn rest(&self) -> &'a str {
        &self.src[self.pos..]
    }

    fn peek(&self) -> Option<char> {
        self.rest().chars().next()
    }

    fn peek_at(&self, ahead: usize) -> Option<char> {
        self.rest().chars().nth(ahead)
    }

    fn bump(&mut self) -> Option<char> {
        let ch = self.peek()?;
        self.pos += ch.len_utf8();
        if ch == '\n' {
            self.line += 1;
            self.col = 1;
        } else {
            self.col += 1;
        }
        Some(ch)
    }

    fn location(&self) -> Location {
        Location::new(self.line, self.col, self.pos as u32)
    }

    fn starts_with(&self, prefix: &str) -> bool {
        self.rest().starts_with(prefix)
    }

    // ---- driver --------------------------------------------------------

    fn run(mut self) -> LexResult {
        let mut tokens: Vec<Token> = Vec::new();
        let mut diagnostics: Vec<Diagnostic> = Vec::new();

        loop {
            match self.next_token() {
                Ok(Some(token)) => {
                    let is_eof = token.kind == TokenKind::Eof;
                    tokens.push(token);
                    if is_eof {
                        break;
                    }
                }
                Ok(None) => continue,
                Err(diagnostic) => {
                    diagnostics.push(diagnostic);
                    if self.bump().is_none() {
                        break;
                    }
                }
            }
        }

        LexResult {
            tokens,
            diagnostics,
        }
    }

    fn next_token(&mut self) -> Result<Option<Token>, Diagnostic> {
        // `skip_trivia` consumes whitespace, block comments and plain line
        // comments; it returns a token only for a `///` documentation comment.
        if let Some(token) = self.skip_trivia()? {
            return Ok(Some(token));
        }
        let start = self.location();

        let Some(ch) = self.peek() else {
            return Ok(Some(Token::new(
                TokenKind::Eof,
                Span::point(start),
                String::new(),
            )));
        };

        if ch == '_' || ch.is_ascii_alphabetic() {
            return Ok(Some(self.lex_identifier(start)));
        }
        if ch.is_ascii_digit() {
            return Ok(Some(self.lex_number(start)?));
        }
        if ch == '"' {
            return Ok(Some(self.lex_text(start)?));
        }
        if ch == '\'' {
            return Ok(Some(self.lex_char(start)?));
        }

        for (text, op) in TWO_CHAR_OPS {
            if self.starts_with(text) {
                self.pos += text.len();
                self.col += text.chars().count() as u32;
                return Ok(Some(Token::new(
                    TokenKind::Operator(op),
                    Span::new(start, self.location()),
                    text,
                )));
            }
        }
        for (text, op) in ONE_CHAR_OPS {
            if self.starts_with(text) {
                self.pos += text.len();
                self.col += 1;
                return Ok(Some(Token::new(
                    TokenKind::Operator(op),
                    Span::new(start, self.location()),
                    text,
                )));
            }
        }
        for (text, punct) in PUNCTS {
            if self.starts_with(text) {
                self.pos += text.len();
                self.col += 1;
                return Ok(Some(Token::new(
                    TokenKind::Punct(punct),
                    Span::new(start, self.location()),
                    text,
                )));
            }
        }

        // Anything else cannot start a token.
        let found = self.bump().unwrap_or(ch);
        Err(Diagnostic::error(
            LexErrorCode::UnexpectedCharacter,
            format!("unexpected character `{}`", found),
            Span::new(start, self.location()),
        )
        .with_help(
            "TideScript has no braces, no `!`, and no `&&`/`||` — use `do … end`, `not`, and `and`/`or`",
        ))
    }

    /// Skip whitespace and comments. Returns `Ok(None)` when only trivia was
    /// consumed; a `///` doc comment is returned as a token so that tooling
    /// can attach it to the following declaration.
    fn skip_trivia(&mut self) -> Result<Option<Token>, Diagnostic> {
        loop {
            match self.peek() {
                Some(c) if c.is_whitespace() => {
                    self.bump();
                }
                Some('/') if self.starts_with("/*") => {
                    self.skip_block_comment()?;
                }
                Some('/') if self.starts_with("///") => {
                    let start = self.location();
                    return Ok(Some(self.lex_doc_comment(start)));
                }
                Some('/') if self.starts_with("//") => {
                    self.skip_line_comment();
                }
                _ => return Ok(None),
            }
        }
    }

    /// `// …` up to (but not including) the newline — trivia, dropped.
    fn skip_line_comment(&mut self) {
        while let Some(c) = self.peek() {
            if c == '\n' {
                break;
            }
            self.bump();
        }
    }

    /// `/// …` up to (but not including) the newline.
    fn lex_doc_comment(&mut self, start: Location) -> Token {
        let mut text = String::new();
        while let Some(c) = self.peek() {
            if c == '\n' {
                break;
            }
            text.push(c);
            self.bump();
        }
        Token::new(TokenKind::DocComment, Span::new(start, self.location()), text)
    }

    /// `/* … */`, nesting allowed.
    fn skip_block_comment(&mut self) -> Result<(), Diagnostic> {
        let start = self.location();
        self.pos += 2;
        self.col += 2;
        let mut depth = 1usize;
        while depth > 0 {
            let Some(c) = self.bump() else {
                return Err(Diagnostic::error(
                    LexErrorCode::UnterminatedComment,
                    "unterminated block comment",
                    Span::new(start, self.location()),
                ));
            };
            if c == '/' && self.starts_with("*") {
                self.bump();
                depth += 1;
            } else if c == '*' && self.starts_with("/") {
                self.bump();
                depth -= 1;
            }
        }
        Ok(())
    }

    fn lex_identifier(&mut self, start: Location) -> Token {
        let mut text = String::new();
        while let Some(c) = self.peek() {
            if c == '_' || c.is_ascii_alphanumeric() {
                text.push(c);
                self.bump();
            } else {
                break;
            }
        }
        let kind = match Keyword::from_str(&text) {
            Some(keyword) => TokenKind::Keyword(keyword),
            None => TokenKind::Ident,
        };
        Token::new(kind, Span::new(start, self.location()), text)
    }

    fn lex_number(&mut self, start: Location) -> Result<Token, Diagnostic> {
        let mut text = String::new();
        let mut is_float = false;

        // Radix-prefixed integer literals.
        if self.peek() == Some('0') {
            if let Some(prefix) = self.peek_at(1) {
                let radix = match prefix {
                    'x' | 'X' => Some(16),
                    'b' | 'B' => Some(2),
                    'o' | 'O' => Some(8),
                    _ => None,
                };
                if let Some(radix) = radix {
                    self.bump();
                    self.bump();
                    text.push('0');
                    text.push(prefix);
                    let digits = self.lex_digits(radix, start)?;
                    if digits.is_empty() {
                        return Err(Diagnostic::error(
                            LexErrorCode::InvalidNumber,
                            format!("expected at least one digit after the `0{}` prefix", prefix),
                            Span::new(start, self.location()),
                        ));
                    }
                    text.push_str(&digits);
                    if self.peek() == Some('.') {
                        return Err(Diagnostic::error(
                            LexErrorCode::InvalidNumber,
                            "a radix-prefixed literal is an integer and cannot have a fraction",
                            Span::new(start, self.location()),
                        ));
                    }
                    return Ok(Token::new(
                        TokenKind::IntLit,
                        Span::new(start, self.location()),
                        text,
                    ));
                }
            }
        }

        // Decimal integer part.
        let integer = self.lex_digits(10, start)?;
        text.push_str(&integer);

        // Fraction — a digit is required on both sides of the `.`.
        //
        // `..` and `..=` are range operators (SYNTAX.md §6.1), so a `.`
        // followed by another `.` ends the integer literal instead of
        // starting a float: `0..9` is a range, not a malformed float.
        if self.peek() == Some('.') {
            match self.peek_at(1) {
                Some(c) if c.is_ascii_digit() => {
                    is_float = true;
                    self.bump();
                    let fraction = self.lex_digits(10, start)?;
                    text.push('.');
                    text.push_str(&fraction);
                }
                Some('.') => {
                    // Range operator — leave both dots for the operator table.
                }
                _ => {
                    return Err(Diagnostic::error(
                        LexErrorCode::InvalidNumber,
                        "expected digits after `.` in a float literal",
                        Span::new(start, self.location()),
                    )
                    .with_help(
                        "a float literal needs a digit on both sides of `.` — `1.` is not a float",
                    ));
                }
            }
        }

        // Exponent — `1e3` is a float.
        if matches!(self.peek(), Some('e') | Some('E')) {
            let after = self.peek_at(1);
            let exponent_is_valid = match after {
                Some(c) if c.is_ascii_digit() => true,
                Some(c) if c == '+' || c == '-' => matches!(self.peek_at(2), Some(d) if d.is_ascii_digit()),
                _ => false,
            };
            if !exponent_is_valid {
                return Err(Diagnostic::error(
                    LexErrorCode::InvalidNumber,
                    "expected digits in the exponent of a float literal",
                    Span::new(start, self.location()),
                ));
            }
            is_float = true;
            self.bump();
            text.push('e');
            if matches!(self.peek(), Some('+') | Some('-')) {
                let sign = self.bump().unwrap();
                text.push(sign);
            }
            let exponent = self.lex_digits(10, start)?;
            text.push_str(&exponent);
        }

        Ok(Token::new(
            if is_float {
                TokenKind::FloatLit
            } else {
                TokenKind::IntLit
            },
            Span::new(start, self.location()),
            text,
        ))
    }

    /// Consume a run of digits for `radix`, validating `_` separators.
    ///
    /// `_` must separate two digits: it may not lead, trail, or repeat. For
    /// decimal literals the exponent marker `e`/`E` ends the run instead of
    /// being reported as an invalid digit.
    fn lex_digits(&mut self, radix: u32, start: Location) -> Result<String, Diagnostic> {
        let mut out = String::new();
        let mut previous_was_separator = false;
        let mut seen_any = false;

        loop {
            let Some(c) = self.peek() else { break };
            if c == '_' {
                if !seen_any || previous_was_separator {
                    return Err(Diagnostic::error(
                        LexErrorCode::InvalidDigitSeparator,
                        "misplaced `_` digit separator: it must sit between two digits",
                        Span::new(start, self.location()),
                    ));
                }
                self.bump();
                out.push('_');
                previous_was_separator = true;
                continue;
            }
            if c.is_digit(radix) {
                self.bump();
                out.push(c);
                previous_was_separator = false;
                seen_any = true;
                continue;
            }
            if radix == 10 && (c == 'e' || c == 'E') {
                break;
            }
            if c.is_ascii_alphanumeric() {
                return Err(Diagnostic::error(
                    LexErrorCode::InvalidDigit,
                    format!("`{}` is not a valid digit in this literal", c),
                    Span::new(start, self.location()),
                ));
            }
            break;
        }

        if previous_was_separator {
            return Err(Diagnostic::error(
                LexErrorCode::InvalidDigitSeparator,
                "misplaced `_` digit separator: it must be followed by a digit",
                Span::new(start, self.location()),
            ));
        }
        Ok(out)
    }

    fn lex_text(&mut self, start: Location) -> Result<Token, Diagnostic> {
        self.bump(); // opening quote
        loop {
            match self.peek() {
                None => {
                    return Err(Diagnostic::error(
                        LexErrorCode::UnterminatedText,
                        "unterminated text literal",
                        Span::new(start, self.location()),
                    ))
                }
                Some('\n') => {
                    return Err(Diagnostic::error(
                        LexErrorCode::UnterminatedText,
                        "unterminated text literal: a newline ends the literal",
                        Span::new(start, self.location()),
                    )
                    .with_help("TideScript has no multiline text literals (D80)"))
                }
                Some('"') => {
                    self.bump();
                    break;
                }
                Some('\\') => {
                    self.bump();
                    self.bump();
                }
                Some(_) => {
                    self.bump();
                }
            }
        }
        let span = Span::new(start, self.location());
        let raw = &self.src[span.start.offset as usize..span.end.offset as usize];
        if let Err((code, message, offset)) = decode_text_literal(raw) {
            return Err(literal_error(code, message, start, offset, raw));
        }
        Ok(Token::new(TokenKind::TextLit, span, raw))
    }

    fn lex_char(&mut self, start: Location) -> Result<Token, Diagnostic> {
        self.bump(); // opening quote
        match self.peek() {
            None | Some('\n') => {
                return Err(Diagnostic::error(
                    LexErrorCode::InvalidCharLiteral,
                    "unterminated character literal",
                    Span::new(start, self.location()),
                ))
            }
            Some('\\') => {
                self.bump();
                self.bump();
            }
            Some('\'') => {
                return Err(Diagnostic::error(
                    LexErrorCode::InvalidCharLiteral,
                    "empty character literal",
                    Span::new(start, self.location()),
                ))
            }
            Some(_) => {
                self.bump();
            }
        }
        if self.peek() != Some('\'') {
            // Too many characters: consume the rest of the literal so that
            // recovery does not produce a cascade of errors, then report.
            while let Some(c) = self.peek() {
                if c == '\n' {
                    break;
                }
                self.bump();
                if c == '\'' {
                    break;
                }
            }
            return Err(Diagnostic::error(
                LexErrorCode::InvalidCharLiteral,
                "a character literal holds exactly one character",
                Span::new(start, self.location()),
            ));
        }
        self.bump(); // closing quote
        let span = Span::new(start, self.location());
        let raw = &self.src[span.start.offset as usize..span.end.offset as usize];
        if let Err((code, message, offset)) = decode_char_literal(raw) {
            return Err(literal_error(code, message, start, offset, raw));
        }
        Ok(Token::new(TokenKind::CharLit, span, raw))
    }
}

/// Build a diagnostic located inside a literal.
fn literal_error(
    code: LexErrorCode,
    message: String,
    start: Location,
    offset: usize,
    raw: &str,
) -> Diagnostic {
    let mut location = start;
    // `start.col` is the column of the opening quote; walk the raw text to the
    // offending byte to place the caret accurately.
    for (index, ch) in raw.char_indices() {
        if index >= offset {
            break;
        }
        location.col += 1;
        if ch == '\n' {
            location.line += 1;
            location.col = 1;
        }
    }
    let end = Location::new(location.line, location.col, location.offset + offset as u32);
    Diagnostic::error(code, message, Span::new(location, end))
}

/// Decode a text literal (including its quotes) into its value.
///
/// Shared by the lexer (which validates) and later stages (which need the
/// value). The error carries the byte offset inside `raw` where the problem
/// was found.
pub fn decode_text_literal(raw: &str) -> Result<String, (LexErrorCode, String, usize)> {
    let bytes = raw.as_bytes();
    if bytes.len() < 2 || bytes[0] != b'"' || bytes[bytes.len() - 1] != b'"' {
        return Err((
            LexErrorCode::UnterminatedText,
            "unterminated text literal".to_string(),
            0,
        ));
    }
    let inner = &raw[1..raw.len() - 1];
    let mut value = String::new();
    let mut chars = inner.char_indices().peekable();
    while let Some((index, ch)) = chars.next() {
        if ch != '\\' {
            value.push(ch);
            continue;
        }
        let Some((_, escape)) = chars.next() else {
            return Err((
                LexErrorCode::InvalidEscape,
                "unterminated escape sequence".to_string(),
                index + 1,
            ));
        };
        match escape {
            'n' => value.push('\n'),
            't' => value.push('\t'),
            'r' => value.push('\r'),
            '0' => value.push('\0'),
            '\\' => value.push('\\'),
            '"' => value.push('"'),
            '\'' => value.push('\''),
            'u' => {
                let (decoded, consumed) = decode_unicode_escape(inner, index + 2)?;
                value.push(decoded);
                // Skip the characters consumed by the escape.
                for _ in 0..consumed {
                    chars.next();
                }
            }
            other => {
                return Err((
                    LexErrorCode::InvalidEscape,
                    format!("unknown escape sequence `\\{}`", other),
                    index + 1,
                ));
            }
        }
    }
    Ok(value)
}

/// Decode a character literal (including its quotes) into its value.
pub fn decode_char_literal(raw: &str) -> Result<String, (LexErrorCode, String, usize)> {
    let bytes = raw.as_bytes();
    if bytes.len() < 3 || bytes[0] != b'\'' || bytes[bytes.len() - 1] != b'\'' {
        return Err((
            LexErrorCode::InvalidCharLiteral,
            "a character literal holds exactly one character".to_string(),
            0,
        ));
    }
    let inner = &raw[1..raw.len() - 1];
    let decoded = decode_text_literal(&format!("\"{}\"", inner)).map_err(|(code, message, off)| {
        (code, message, off + 1)
    })?;
    let count = decoded.chars().count();
    if count != 1 {
        return Err((
            LexErrorCode::InvalidCharLiteral,
            format!(
                "a character literal holds exactly one character, found {}",
                count
            ),
            1,
        ));
    }
    Ok(decoded)
}

/// Decode `\u{…}` starting at `index` (the position after `u`).
///
/// Returns the character and the number of characters consumed after `{`.
fn decode_unicode_escape(
    inner: &str,
    index: usize,
) -> Result<(char, usize), (LexErrorCode, String, usize)> {
    // `index` points at the `{` that opens the escape.
    let after_brace = &inner[index + 1..];
    let Some(close) = after_brace.find('}') else {
        return Err((
            LexErrorCode::InvalidUnicodeEscape,
            "unterminated `\\u{…}` escape: expected a closing `}`".to_string(),
            index,
        ));
    };
    let digits = &after_brace[..close];
    if digits.is_empty() || digits.len() > 6 {
        return Err((
            LexErrorCode::InvalidUnicodeEscape,
            "a `\\u{…}` escape needs 1 to 6 hexadecimal digits".to_string(),
            index,
        ));
    }
    if !digits.chars().all(|c| c.is_ascii_hexdigit()) {
        return Err((
            LexErrorCode::InvalidUnicodeEscape,
            "a `\\u{…}` escape may only contain hexadecimal digits".to_string(),
            index,
        ));
    }
    let value = u32::from_str_radix(digits, 16).map_err(|_| {
        (
            LexErrorCode::InvalidUnicodeEscape,
            "invalid code point in `\\u{…}` escape".to_string(),
            index,
        )
    })?;
    let ch = char::from_u32(value).ok_or((
        LexErrorCode::InvalidUnicodeEscape,
        format!("`\\u{{{}}}` is not a Unicode scalar value", digits),
        index,
    ))?;
    // `consumed` counts the characters the escape occupies from the opening
    // `{`: the brace itself, the digits, and the closing brace.
    Ok((ch, digits.chars().count() + 2))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn kinds(src: &str) -> Vec<TokenKind> {
        lex(src)
            .tokens
            .iter()
            .map(|t| t.kind)
            .filter(|k| *k != TokenKind::DocComment)
            .collect()
    }

    fn texts(src: &str) -> Vec<String> {
        lex(src)
            .tokens
            .iter()
            .filter(|t| t.kind != TokenKind::Eof && t.kind != TokenKind::DocComment)
            .map(|t| t.text.clone())
            .collect()
    }

    fn errors(src: &str) -> Vec<&'static str> {
        lex(src)
            .diagnostics
            .iter()
            .map(|d| d.code)
            .collect()
    }

    #[test]
    fn identifiers_and_keywords() {
        assert_eq!(
            kinds("unit app.main;"),
            vec![
                TokenKind::Keyword(Keyword::Unit),
                TokenKind::Ident,
                TokenKind::Punct(Punct::Dot),
                TokenKind::Ident,
                TokenKind::Punct(Punct::Semicolon),
                TokenKind::Eof,
            ]
        );
    }

    #[test]
    fn reserved_keywords_are_keywords() {
        assert_eq!(
            kinds("match"),
            vec![TokenKind::Keyword(Keyword::Match), TokenKind::Eof]
        );
    }

    #[test]
    fn numeric_literals() {
        assert_eq!(kinds("42")[0], TokenKind::IntLit);
        assert_eq!(kinds("3.14")[0], TokenKind::FloatLit);
        assert_eq!(kinds("1e3")[0], TokenKind::FloatLit);
        assert_eq!(kinds("1.0e-9")[0], TokenKind::FloatLit);
        assert_eq!(kinds("0xFF")[0], TokenKind::IntLit);
        assert_eq!(kinds("0b1010_1010")[0], TokenKind::IntLit);
        assert_eq!(kinds("0o755")[0], TokenKind::IntLit);
        assert_eq!(kinds("1_000_000")[0], TokenKind::IntLit);
        assert_eq!(texts("1_000_000")[0], "1_000_000");
    }

    #[test]
    fn numeric_errors() {
        assert_eq!(errors("1."), vec!["TDS-L0005"]);
        assert_eq!(errors("1e"), vec!["TDS-L0005"]);
        assert_eq!(errors("1__0"), vec!["TDS-L0006"]);
        assert_eq!(errors("1_"), vec!["TDS-L0006"]);
        assert_eq!(errors("0b2"), vec!["TDS-L0009"]);
        assert_eq!(errors("0x"), vec!["TDS-L0005"]);
    }

    #[test]
    fn ranges_are_not_mistaken_for_floats() {
        // `0..9` and `0..=9` are range expressions (SYNTAX.md §6.1), not
        // malformed float literals — with or without spaces.
        assert_eq!(
            kinds("0..9"),
            vec![
                TokenKind::IntLit,
                TokenKind::Operator(Op::DotDot),
                TokenKind::IntLit,
                TokenKind::Eof,
            ]
        );
        assert_eq!(
            kinds("0..=9"),
            vec![
                TokenKind::IntLit,
                TokenKind::Operator(Op::DotDotEq),
                TokenKind::IntLit,
                TokenKind::Eof,
            ]
        );
        assert_eq!(texts("0..9")[1], "..");
        assert_eq!(texts("0..=9")[1], "..=");
    }

    #[test]
    fn a_leading_dot_is_punctuation_not_a_float() {
        // `.5` is a grammar error (M2), not a lexical one: the lexer sees the
        // punctuation `.` followed by the integer `5`. It must not invent a
        // float token, and it must not report a lexical error either.
        assert_eq!(
            kinds(".5"),
            vec![
                TokenKind::Punct(Punct::Dot),
                TokenKind::IntLit,
                TokenKind::Eof,
            ]
        );
        assert!(errors(".5").is_empty());
    }

    #[test]
    fn underscore_starts_an_identifier_not_a_number() {
        // `_1` is a legal identifier: the separator rule applies to digits only.
        assert_eq!(kinds("_1"), vec![TokenKind::Ident, TokenKind::Eof]);
        assert!(errors("_1").is_empty());
    }

    #[test]
    fn text_and_char_literals() {
        assert_eq!(kinds("\"hi\""), vec![TokenKind::TextLit, TokenKind::Eof]);
        assert_eq!(kinds("'a'"), vec![TokenKind::CharLit, TokenKind::Eof]);
        assert_eq!(decode_text_literal("\"a\\nb\"").unwrap(), "a\nb");
        assert_eq!(decode_char_literal("'\\u{00E9}'").unwrap(), "é");
        assert_eq!(errors("\"abc"), vec!["TDS-L0002"]);
        assert_eq!(errors("'ab'"), vec!["TDS-L0003"]);
        assert_eq!(errors("\"\\q\""), vec!["TDS-L0004"]);
        assert_eq!(errors("\"\\u{110000}\""), vec!["TDS-L0007"]);
    }

    #[test]
    fn comments() {
        // Line comments are trivia; doc comments are tokens.
        let result = lex("// a comment\n/// a doc comment\nunit x;");
        assert!(result.diagnostics.is_empty());
        assert!(result
            .tokens
            .iter()
            .any(|t| t.kind == TokenKind::DocComment && t.text.starts_with("///")));
    }

    #[test]
    fn nested_block_comments() {
        assert!(lex("/* a /* nested */ still a comment */ unit x;").diagnostics.is_empty());
        assert_eq!(errors("/* never closed"), vec!["TDS-L0008"]);
    }

    #[test]
    fn operators_use_maximal_munch() {
        assert_eq!(texts("a:=b")[1], ":=");
        assert_eq!(texts("a<=b")[1], "<=");
        assert_eq!(texts("a..=b")[1], "..=");
        assert_eq!(texts("a->b")[1], "->");
        assert_eq!(texts("a!=b")[1], "!=");
    }

    #[test]
    fn braces_and_bang_are_rejected() {
        assert_eq!(errors("{"), vec!["TDS-L0001"]);
        assert_eq!(errors("!"), vec!["TDS-L0001"]);
    }

    #[test]
    fn non_ascii_identifiers_are_rejected() {
        assert_eq!(errors("héllo"), vec!["TDS-L0001"]);
    }

    #[test]
    fn spans_are_accurate() {
        let result = lex("unit app;\nvar x := 1;");
        let var_token = result
            .tokens
            .iter()
            .find(|t| t.text == "var")
            .expect("var token");
        assert_eq!(var_token.span.start.line, 2);
        assert_eq!(var_token.span.start.col, 1);
        assert_eq!(var_token.span.start.offset, 10);
    }
}
