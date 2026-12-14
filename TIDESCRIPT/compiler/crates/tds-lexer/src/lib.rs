//! `tds-lexer` — the TideScript lexer (milestone M1).
//!
//! This crate implements the lexical rules of `specification/SYNTAX.md` §8
//! exactly, and nothing more: it turns source text into a token stream with
//! precise source locations, and reports lexical errors with stable diagnostic
//! codes (`TDS-L0001…`).
//!
//! What this crate is **not**: it is not a parser, a type checker, or a
//! compiler front end. It does not decide whether a token sequence is a valid
//! program — that is M2/M3 work. It only guarantees that the byte stream was
//! divided into tokens according to the specification.
//!
//! Design notes:
//!
//! * No external dependencies (project rule 9) — `std` only.
//! * Identifiers are ASCII-only (D80); a non-ASCII character outside a string
//!   or character literal is a lexical error, not an identifier.
//! * The keyword registry is **frozen** at M1 (D74 keeps concurrency keywords
//!   unreserved). `ACTIVE_KEYWORDS` and `RESERVED_KEYWORDS` are the single
//!   source of truth for the compiler; a test asserts they match both the
//!   specification and the retired Python prototype.

pub mod diagnostic;
pub mod keyword;
pub mod lexer;
pub mod span;
pub mod token;

pub use diagnostic::{render, Diagnostic, LexErrorCode, Severity};
pub use keyword::{Keyword, ACTIVE_KEYWORDS, KEYWORDS, RESERVED_KEYWORDS};
pub use lexer::{lex, LexResult};
pub use span::{Location, Span};
pub use token::{Op, Punct, Token, TokenKind, ALL_OPERATORS, ALL_PUNCTUATION};

/// The version of the TideScript language this lexer implements.
pub const LANGUAGE_VERSION: &str = "0.1.0-m1";
