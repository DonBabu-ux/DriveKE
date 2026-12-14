//! `tds-sema` — semantic analysis and foundational type checking (M2.x).
//!
//! This crate sits between the parser and (future) code generation. It takes
//! a [`tds_ast::Unit`] and checks the rules the M0.2 type-system
//! specification already fixed:
//!
//! * name resolution and scope handling (D30),
//! * `var`/`const` declaration semantics (D1, D2, D32),
//! * primitive type checking (D25–D27),
//! * expression and operator typing (M0.2 §5),
//! * function and return validation (M0.2 §4, §5.11),
//! * `when` condition validation (M0.2 §5.8/§5.9).
//!
//! ## What this crate is not
//!
//! It is **not** a borrow checker, a capability checker, an effect checker, a
//! bytecode emitter, a VM or a runtime. The ownership, security and execution
//! models exist as approved design documents (`MEMORY_MODEL.md`,
//! `SECURITY_MODEL.md`, `EXECUTION_MODEL.md`) and their rules are *not*
//! enforced here.
//!
//! A program that passes this analyser is **syntactically and (foundationally)
//! semantically valid** — not executable, and not memory- or security-safe.

pub mod analyzer;
pub mod builtins;
pub mod diagnostic;
pub mod symbols;
pub mod types;

pub use analyzer::{AnalysisResult, Analyzer};
pub use diagnostic::{SemanticDiagnostic, SemanticErrorCode};
pub use types::Type;