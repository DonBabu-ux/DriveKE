//! Semantic diagnostics — the `TDS-T` family (milestone M2.x).
//!
//! The M0.2 type-system specification assigned `TDS-T0001`…`TDS-T0016` to the
//! static type checker ([`specification/TYPE_SYSTEM.md`](../../specification/TYPE_SYSTEM.md)
//! §10). This crate implements that catalog; it does not invent a parallel
//! family. One code was added by decision **D87**:
//!
//! * `TDS-T0017` — unknown identifier (a name that is in no enclosing scope).
//!
//! The catalog already had codes for unknown *types* (`TDS-T0001`) and for
//! unknown *members* (`TDS-T0005`), but not for an unknown plain identifier,
//! which is the single most common semantic error in a program.
//!
//! Every code has exactly one condition. A code's *condition* is stable: the
//! wording of a message may change, the meaning may not.

use tds_lexer::{render, Severity, Span};

/// The stable semantic error codes.
///
/// These are the `TDS-T` codes from the approved M0.2 catalog. Codes that
/// belong to later milestones (`TDS-B` ownership, `TDS-S` security,
/// `TDS-R` runtime) are deliberately absent — those checkers do not exist.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SemanticErrorCode {
    /// `TDS-T0001` — unknown type name.
    UnknownType,
    /// `TDS-T0002` — type mismatch (expected X, found Y).
    TypeMismatch,
    /// `TDS-T0003` — a type cannot be inferred; annotate it.
    CannotInfer,
    /// `TDS-T0004` — assignment to an immutable place.
    ImmutableAssignment,
    /// `TDS-T0005` — unknown label, field, or method.
    UnknownMember,
    /// `TDS-T0006` — a required field is missing from a construction.
    MissingField,
    /// `TDS-T0007` — arity mismatch (call, tuple, generic argument list).
    ArityMismatch,
    /// `TDS-T0008` — an operator is not defined for these operand types.
    InvalidOperands,
    /// `TDS-T0009` — a condition is not `Bool`.
    InvalidCondition,
    /// `TDS-T0010` — `?` used outside an Option/Result context.
    InvalidPropagation,
    /// `TDS-T0011` — a literal value does not fit the contextual type.
    LiteralOutOfRange,
    /// `TDS-T0012` — return type mismatch, missing `give`, or fall-off.
    InvalidReturn,
    /// `TDS-T0013` — shadowing a predeclared name.
    PredeclaredShadow,
    /// `TDS-T0014` — duplicate definition in the same scope.
    DuplicateDefinition,
    /// `TDS-T0015` — `when` branches do not unify.
    BranchTypeMismatch,
    /// `TDS-T0016` — an item is not visible from here.
    NotVisible,
    /// `TDS-T0017` — unknown identifier (D87).
    UnknownIdentifier,
}

impl SemanticErrorCode {
    /// The stable code string.
    pub fn code(self) -> &'static str {
        match self {
            SemanticErrorCode::UnknownType => "TDS-T0001",
            SemanticErrorCode::TypeMismatch => "TDS-T0002",
            SemanticErrorCode::CannotInfer => "TDS-T0003",
            SemanticErrorCode::ImmutableAssignment => "TDS-T0004",
            SemanticErrorCode::UnknownMember => "TDS-T0005",
            SemanticErrorCode::MissingField => "TDS-T0006",
            SemanticErrorCode::ArityMismatch => "TDS-T0007",
            SemanticErrorCode::InvalidOperands => "TDS-T0008",
            SemanticErrorCode::InvalidCondition => "TDS-T0009",
            SemanticErrorCode::InvalidPropagation => "TDS-T0010",
            SemanticErrorCode::LiteralOutOfRange => "TDS-T0011",
            SemanticErrorCode::InvalidReturn => "TDS-T0012",
            SemanticErrorCode::PredeclaredShadow => "TDS-T0013",
            SemanticErrorCode::DuplicateDefinition => "TDS-T0014",
            SemanticErrorCode::BranchTypeMismatch => "TDS-T0015",
            SemanticErrorCode::NotVisible => "TDS-T0016",
            SemanticErrorCode::UnknownIdentifier => "TDS-T0017",
        }
    }
}

/// A second source location that explains a diagnostic.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RelatedInformation {
    pub span: Span,
    pub message: String,
}

/// A semantic diagnostic.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SemanticDiagnostic {
    pub severity: Severity,
    pub code: &'static str,
    pub message: String,
    /// The primary source location.
    pub span: Span,
    /// An optional second location (e.g. the declaration of a duplicate).
    pub related: Option<RelatedInformation>,
    /// Optional guidance shown under the message.
    pub help: Option<String>,
}

impl SemanticDiagnostic {
    pub fn error(code: SemanticErrorCode, message: impl Into<String>, span: Span) -> Self {
        SemanticDiagnostic {
            severity: Severity::Error,
            code: code.code(),
            message: message.into(),
            span,
            related: None,
            help: None,
        }
    }

    pub fn with_help(mut self, help: impl Into<String>) -> Self {
        self.help = Some(help.into());
        self
    }

    pub fn with_related(mut self, span: Span, message: impl Into<String>) -> Self {
        self.related = Some(RelatedInformation {
            span,
            message: message.into(),
        });
        self
    }

    /// Render the diagnostic with a source excerpt, in the same shape the
    /// lexer and the parser use.
    pub fn render(&self, file: &str, source: &str) -> String {
        let mut out = render(
            self.severity,
            self.code,
            &self.message,
            self.span,
            self.help.as_deref(),
            file,
            source,
        );
        if let Some(related) = &self.related {
            out.push_str(&format!(
                "  --> {}:{}:{}: {}\n",
                file, related.span.start.line, related.span.start.col, related.message
            ));
        }
        out
    }
}
