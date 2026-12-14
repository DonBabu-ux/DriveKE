//! Diagnostics: stable codes, honest messages, and rendering.
//!
//! Lexical diagnostics use the `TDS-L` family (`TDS-L0001…TDS-L0009`), which
//! is new in M1. The other families are already assigned by the M0
//! specification: `TDS-T` (types), `TDS-B` (borrow/ownership), `TDS-S`
//! (security), `TDS-R` (runtime).

use crate::span::Span;

/// Severity of a diagnostic.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Severity {
    Error,
    Warning,
}

impl Severity {
    pub fn as_str(self) -> &'static str {
        match self {
            Severity::Error => "error",
            Severity::Warning => "warning",
        }
    }
}

/// The stable lexical error codes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LexErrorCode {
    /// `TDS-L0001` — a character that cannot start any token.
    UnexpectedCharacter,
    /// `TDS-L0002` — a text literal that is not terminated before the line ends.
    UnterminatedText,
    /// `TDS-L0003` — a character literal that is malformed or not terminated.
    InvalidCharLiteral,
    /// `TDS-L0004` — an escape sequence that the language does not define.
    InvalidEscape,
    /// `TDS-L0005` — a malformed numeric literal (missing digits, bad exponent).
    InvalidNumber,
    /// `TDS-L0006` — a misplaced `_` digit separator.
    InvalidDigitSeparator,
    /// `TDS-L0007` — a malformed `\u{...}` escape.
    InvalidUnicodeEscape,
    /// `TDS-L0008` — a block comment that is never closed.
    UnterminatedComment,
    /// `TDS-L0009` — a digit that is not valid for the literal's radix.
    InvalidDigit,
}

impl LexErrorCode {
    pub fn code(self) -> &'static str {
        match self {
            LexErrorCode::UnexpectedCharacter => "TDS-L0001",
            LexErrorCode::UnterminatedText => "TDS-L0002",
            LexErrorCode::InvalidCharLiteral => "TDS-L0003",
            LexErrorCode::InvalidEscape => "TDS-L0004",
            LexErrorCode::InvalidNumber => "TDS-L0005",
            LexErrorCode::InvalidDigitSeparator => "TDS-L0006",
            LexErrorCode::InvalidUnicodeEscape => "TDS-L0007",
            LexErrorCode::UnterminatedComment => "TDS-L0008",
            LexErrorCode::InvalidDigit => "TDS-L0009",
        }
    }
}

/// A diagnostic produced by the lexer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Diagnostic {
    pub severity: Severity,
    pub code: &'static str,
    pub message: String,
    pub span: Span,
    /// Optional extra guidance shown under the message.
    pub help: Option<String>,
}

impl Diagnostic {
    pub fn error(code: LexErrorCode, message: impl Into<String>, span: Span) -> Self {
        Diagnostic {
            severity: Severity::Error,
            code: code.code(),
            message: message.into(),
            span,
            help: None,
        }
    }

    pub fn with_help(mut self, help: impl Into<String>) -> Self {
        self.help = Some(help.into());
        self
    }

    /// Render the diagnostic with a source excerpt, in the familiar
    /// `error[CODE]: message` + caret form.
    pub fn render(&self, file: &str, source: &str) -> String {
        render(
            self.severity,
            self.code,
            &self.message,
            self.span,
            self.help.as_deref(),
            file,
            source,
        )
    }
}

/// Render any diagnostic in the standard form.
///
/// This is shared by the lexer and the parser so that both report errors in
/// exactly the same shape:
///
/// ```text
/// error[TDS-L0002]: unterminated text literal
///   --> src/main.tds:3:14
///   |
/// 3 |     var x := "unterminated;
///   |              ^^^^^^^^^^^^^^
/// ```
pub fn render(
    severity: Severity,
    code: &str,
    message: &str,
    span: Span,
    help: Option<&str>,
    file: &str,
    source: &str,
) -> String {
    let mut out = String::new();
    out.push_str(&format!(
        "{}[{}]: {}\n",
        severity.as_str(),
        code,
        message
    ));
    out.push_str(&format!(
        "  --> {}:{}:{}\n",
        file, span.start.line, span.start.col
    ));

    let line_text = source
        .lines()
        .nth(span.start.line.saturating_sub(1) as usize)
        .unwrap_or("");
    let gutter = span.start.line.to_string();
    let pad = " ".repeat(gutter.len());
    out.push_str(&format!("{} |\n", pad));
    out.push_str(&format!("{} | {}\n", gutter, line_text));
    let width = (span.byte_len().max(1) as usize).min(line_text.len().max(1));
    let caret_col = span.start.col.saturating_sub(1) as usize;
    out.push_str(&format!(
        "{} | {}{}\n",
        pad,
        " ".repeat(caret_col),
        "^".repeat(width)
    ));
    if let Some(help) = help {
        out.push_str(&format!("{} = help: {}\n", pad, help));
    }
    out
}
