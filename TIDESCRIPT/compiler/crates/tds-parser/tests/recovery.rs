//! Error-recovery tests (M2).
//!
//! `specification/COMPILER_READINESS.md` §5 requires that one parse reports
//! **all** syntax errors in a file, not just the first, and §7.4 requires a
//! demonstration on an intentionally broken program.

use std::fs;
use std::path::{Path, PathBuf};

use tds_lexer::lex;
use tds_parser::Parser;

fn fixture(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("fixtures")
        .join(name)
}

fn parse_file(path: &Path) -> tds_parser::ParseResult {
    let source = fs::read_to_string(path).expect("the fixture is readable");
    let lexed = lex(&source);
    assert!(
        lexed.diagnostics.is_empty(),
        "the fixture must be lexically well-formed: {:?}",
        lexed.diagnostics
    );
    Parser::new(lexed.tokens).parse_unit_file()
}

#[test]
fn one_parse_reports_every_error_in_the_file() {
    let path = fixture("multiple_errors.tds");
    let result = parse_file(&path);

    let codes: Vec<&str> = result
        .diagnostics
        .iter()
        .map(|diagnostic| diagnostic.code)
        .collect();

    assert!(
        codes.len() >= 5,
        "expected at least five diagnostics, got {:?}",
        codes
    );

    // The five distinct mistakes in the fixture.
    for expected in [
        "TDS-P0002", // missing `;` after `var x := 1`
        "TDS-P0002", // missing initializer
        "TDS-P0005", // non-associative comparison
        "TDS-P0004", // assignment to a literal
        "TDS-P0002", // missing parameter type
    ] {
        assert!(
            codes.contains(&expected),
            "expected a `{}` diagnostic, got {:?}",
            expected,
            codes
        );
    }
}

#[test]
fn diagnostics_carry_a_useful_location_and_message() {
    let path = fixture("multiple_errors.tds");
    let result = parse_file(&path);

    for diagnostic in &result.diagnostics {
        assert!(
            diagnostic.span.start.line >= 1,
            "every diagnostic needs a source position"
        );
        assert!(
            !diagnostic.message.is_empty(),
            "every diagnostic needs a message"
        );
        assert!(
            diagnostic.code.starts_with("TDS-P"),
            "syntax diagnostics use the TDS-P family"
        );
    }
}

#[test]
fn a_recovered_parse_still_produces_the_parts_it_could() {
    // Recovery must not throw the file away: the items that parsed cleanly
    // are still in the tree.
    let path = fixture("multiple_errors.tds");
    let result = parse_file(&path);
    let unit = result.unit.expect("the unit survives recovery");
    assert_eq!(unit.path.len(), 2);
    assert_eq!(unit.path[0].name, "app");
    assert_eq!(unit.path[1].name, "recovery");
    assert!(
        unit.items.len() >= 1,
        "the first function should still have been parsed"
    );
}

#[test]
fn recovery_never_consumes_a_block_closer() {
    // D3's single-`end` rule makes `end` placement load-bearing: recovery
    // must not swallow an `end` that belongs to an enclosing block.
    let source = "unit app.x;\nfn f() -> Void do\n    var a := ;\nend\n";
    let lexed = lex(source);
    let result = Parser::new(lexed.tokens).parse_unit_file();
    assert!(!result.is_ok());
    let unit = result.unit.expect("the unit survives recovery");
    assert_eq!(unit.items.len(), 1, "the function item survives recovery");
}

#[test]
fn a_clean_file_produces_no_diagnostics() {
    let source = "unit app.clean;\nfn main() -> Void do\n    give;\nend\n";
    let lexed = lex(source);
    let result = Parser::new(lexed.tokens).parse_unit_file();
    assert!(result.is_ok(), "{:#?}", result.diagnostics);
    assert!(result.unit.is_some());
}
