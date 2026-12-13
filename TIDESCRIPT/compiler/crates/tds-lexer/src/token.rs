//! Tokens produced by the lexer.

use crate::keyword::Keyword;
use crate::span::Span;

/// Operator tokens. The set is exactly the operator inventory of
/// `specification/SYNTAX.md` §6.1 / §15 — no `&&`, `||`, `!`, or braces.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Op {
    /// `:=`
    Declare,
    /// `=`
    Assign,
    /// `+=`
    PlusAssign,
    /// `-=`
    MinusAssign,
    /// `*=`
    StarAssign,
    /// `/=`
    SlashAssign,
    /// `%=`
    PercentAssign,
    /// `->`
    Arrow,
    /// `..=`
    DotDotEq,
    /// `..`
    DotDot,
    /// `<<`
    Shl,
    /// `>>`
    Shr,
    /// `<=`
    LtEq,
    /// `>=`
    GtEq,
    /// `==`
    EqEq,
    /// `!=`
    NotEq,
    /// `<`
    Lt,
    /// `>`
    Gt,
    /// `+`
    Plus,
    /// `-`
    Minus,
    /// `*`
    Star,
    /// `/`
    Slash,
    /// `%`
    Percent,
    /// `&`
    Amp,
    /// `|`
    Pipe,
    /// `^`
    Caret,
    /// `?`
    Question,
}

impl Op {
    /// The operator as it appears in source.
    pub fn as_str(self) -> &'static str {
        match self {
            Op::Declare => ":=",
            Op::Assign => "=",
            Op::PlusAssign => "+=",
            Op::MinusAssign => "-=",
            Op::StarAssign => "*=",
            Op::SlashAssign => "/=",
            Op::PercentAssign => "%=",
            Op::Arrow => "->",
            Op::DotDotEq => "..=",
            Op::DotDot => "..",
            Op::Shl => "<<",
            Op::Shr => ">>",
            Op::LtEq => "<=",
            Op::GtEq => ">=",
            Op::EqEq => "==",
            Op::NotEq => "!=",
            Op::Lt => "<",
            Op::Gt => ">",
            Op::Plus => "+",
            Op::Minus => "-",
            Op::Star => "*",
            Op::Slash => "/",
            Op::Percent => "%",
            Op::Amp => "&",
            Op::Pipe => "|",
            Op::Caret => "^",
            Op::Question => "?",
        }
    }
}

/// Every operator token, longest-first for maximal munch.
///
/// The inventory is the one in `specification/SYNTAX.md` §6.1 and §15:
/// 15 two-character operators and 12 one-character operators. `.` and `:`
/// are **punctuation**, not operators (§15 punctuation inventory).
pub const ALL_OPERATORS: [Op; 27] = [
    Op::Declare,
    Op::PlusAssign,
    Op::MinusAssign,
    Op::StarAssign,
    Op::SlashAssign,
    Op::PercentAssign,
    Op::Arrow,
    Op::DotDotEq,
    Op::DotDot,
    Op::Shl,
    Op::Shr,
    Op::LtEq,
    Op::GtEq,
    Op::EqEq,
    Op::NotEq,
    Op::Lt,
    Op::Gt,
    Op::Assign,
    Op::Plus,
    Op::Minus,
    Op::Star,
    Op::Slash,
    Op::Percent,
    Op::Amp,
    Op::Pipe,
    Op::Caret,
    Op::Question,
];

/// Punctuation tokens.
///
/// The inventory is the punctuation inventory of `specification/SYNTAX.md`
/// §15: `; , . ( ) [ ] :` — eight symbols, each with exactly one meaning.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Punct {
    /// `(`
    LParen,
    /// `)`
    RParen,
    /// `[`
    LBracket,
    /// `]`
    RBracket,
    /// `;`
    Semicolon,
    /// `,`
    Comma,
    /// `.`
    Dot,
    /// `:`
    Colon,
}

impl Punct {
    pub fn as_str(self) -> &'static str {
        match self {
            Punct::LParen => "(",
            Punct::RParen => ")",
            Punct::LBracket => "[",
            Punct::RBracket => "]",
            Punct::Semicolon => ";",
            Punct::Comma => ",",
            Punct::Dot => ".",
            Punct::Colon => ":",
        }
    }
}

/// Every punctuation token (`specification/SYNTAX.md` §15).
pub const ALL_PUNCTUATION: [Punct; 8] = [
    Punct::LParen,
    Punct::RParen,
    Punct::LBracket,
    Punct::RBracket,
    Punct::Semicolon,
    Punct::Comma,
    Punct::Dot,
    Punct::Colon,
];

/// The kind of a token.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TokenKind {
    /// An identifier (`[A-Za-z_][A-Za-z0-9_]*`).
    Ident,
    /// A keyword — active or reserved.
    Keyword(Keyword),
    /// An integer literal.
    IntLit,
    /// A float literal.
    FloatLit,
    /// A text literal.
    TextLit,
    /// A character literal.
    CharLit,
    /// A `///` documentation comment, emitted as a token so tooling can attach
    /// it to the following declaration.
    DocComment,
    /// An operator.
    Operator(Op),
    /// Punctuation.
    Punct(Punct),
    /// End of file.
    Eof,
}

impl TokenKind {
    /// A stable, machine-friendly name — used by `tide emit tokens` and by
    /// the cross-lexer comparison tool.
    pub fn name(self) -> &'static str {
        match self {
            TokenKind::Ident => "IDENT",
            TokenKind::Keyword(_) => "KEYWORD",
            TokenKind::IntLit => "INT",
            TokenKind::FloatLit => "FLOAT",
            TokenKind::TextLit => "TEXT",
            TokenKind::CharLit => "CHAR",
            TokenKind::DocComment => "DOC",
            TokenKind::Operator(_) => "OP",
            TokenKind::Punct(_) => "PUNCT",
            TokenKind::Eof => "EOF",
        }
    }
}

/// A lexed token.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Token {
    pub kind: TokenKind,
    pub span: Span,
    /// The exact source text of the token.
    pub text: String,
}

impl Token {
    pub fn new(kind: TokenKind, span: Span, text: impl Into<String>) -> Self {
        Token {
            kind,
            span,
            text: text.into(),
        }
    }
}
