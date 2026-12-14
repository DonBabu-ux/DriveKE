//! `tds-parser` — the TideScript parser (milestone M2).
//!
//! A recursive-descent parser implementing `specification/GRAMMAR.ebnf` 1:1.
//! It turns a token stream into a [`tds_ast::Unit`] and reports every syntax
//! error it finds with the stable `TDS-P` diagnostic family.
//!
//! What this crate is **not**: it is not a type checker, a borrow checker or
//! an executor. A file that parses is *grammatical* — nothing more. No
//! TideScript program has ever been run.
//!
//! ```no_run
//! use tds_lexer::lex;
//! use tds_parser::Parser;
//!
//! let source = "unit app.main;\n";
//! let lexed = lex(source);
//! let result = Parser::new(lexed.tokens).parse_unit_file();
//! assert!(result.is_ok());
//! ```

pub mod diagnostic;
pub mod parser;

pub use diagnostic::{SyntaxDiagnostic, SyntaxErrorCode};
pub use parser::{is_lvalue, ParseResult, Parser, SyntaxError};
