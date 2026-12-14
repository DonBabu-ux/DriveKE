//! Syntax diagnostics — the `TDS-P` family (milestone M2).
//!
//! The M0 specification assigned `TDS-T` (types), `TDS-B` (ownership and
//! borrows), `TDS-S` (security) and `TDS-R` (runtime) to their areas. Syntax
//! diagnostics get their own family, `TDS-P` (parse), fixed by decision **D86**.
//!
//! Every code has exactly one condition. A code's *condition* is stable: the
//! wording of a message may change, the meaning may not.

use tds_lexer::{render, Severity, Span};

/// The stable syntax error codes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SyntaxErrorCode {
    /// `TDS-P0001` — a token that cannot appear in this position.
    UnexpectedToken,
    /// `TDS-P0002` — a required token is missing (`;`, `end`, `:`, …).
    MissingToken,
    /// `TDS-P0003` — a keyword was used where an identifier is required.
    KeywordAsIdentifier,
    /// `TDS-P0004` — the left-hand side of an assignment is not assignable.
    InvalidAssignmentTarget,
    /// `TDS-P0005` — a non-associative operator was chained (comparison/range).
    NonAssociativeChain,
    /// `TDS-P0006` — a declaration is not permitted in this position.
    DeclarationNotAllowed,
    /// `TDS-P0007` — a literal was required, or an invalid literal was used.
    InvalidLiteral,
}

impl SyntaxErrorCode {
    pub fn code(self) -> &'static str {
        match self {
            SyntaxErrorCode::UnexpectedToken => "TDS-P0001",
            SyntaxErrorCode::MissingToken => "TDS-P0002",
            SyntaxErrorCode::KeywordAsIdentifier => "TDS-P0003",
            SyntaxErrorCode::InvalidAssignmentTarget => "TDS-P0004",
            SyntaxErrorCode::NonAssociativeChain => "TDS-P0005",
            SyntaxErrorCode::DeclarationNotAllowed => "TDS-P0006",
            SyntaxErrorCode::InvalidLiteral => "TDS-P0007",
        }
    }
}

/// A syntax diagnostic.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SyntaxDiagnostic {
    pub severity: Severity,
    pub code: &'static str,
    pub message: String,
    pub span: Span,
    /// Optional guidance shown under the message.
    pub help: Option<String>,
}

impl SyntaxDiagnostic {
    pub fn error(code: SyntaxErrorCode, message: impl Into<String>, span: Span) -> Self {
        SyntaxDiagnostic {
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

    /// Render the diagnostic with a source excerpt.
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
