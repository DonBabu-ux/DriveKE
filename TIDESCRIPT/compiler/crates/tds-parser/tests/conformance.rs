//! Syntax conformance tests (M2).
//!
//! Every file in `tests/conformance/syntax/` is executed against the real
//! Rust parser:
//!
//! * `valid_*.tds` must parse with **no** diagnostic;
//! * `invalid_*.tds` must be rejected with the **specific** expected code —
//!   not merely "some error".
//!
//! This is the migration of the corpus from the retired Python prototype
//! (`specification/COMPILER_READINESS.md` §7.2).

use std::fs;
use std::path::{Path, PathBuf};

use tds_lexer::lex;
use tds_parser::Parser;

/// The diagnostic code each invalid case must produce.
const EXPECTED_CODES: &[(&str, &str)] = &[
    ("invalid_alloc_missing_target.tds", "TDS-P0001"),
    ("invalid_array_unterminated.tds", "TDS-P0002"),
    ("invalid_assign_to_literal.tds", "TDS-P0004"),
    ("invalid_borrow_missing_operand.tds", "TDS-P0001"),
    ("invalid_control_dangling_otherwise.tds", "TDS-P0001"),
    ("invalid_control_each_no_binding.tds", "TDS-P0003"),
    ("invalid_decl_bare_colon_equals.tds", "TDS-P0002"),
    ("invalid_decl_no_initializer.tds", "TDS-P0002"),
    ("invalid_defer_missing_end.tds", "TDS-P0002"),
    ("invalid_effect_missing_name.tds", "TDS-P0003"),
    ("invalid_enum_positional_payload.tds", "TDS-P0002"),
    ("invalid_enum_variant_keyword_name.tds", "TDS-P0003"),
    ("invalid_expr_assignment_in_condition.tds", "TDS-P0001"),
    ("invalid_expr_chained_comparison.tds", "TDS-P0005"),
    ("invalid_foreign_in_record.tds", "TDS-P0006"),
    ("invalid_foreign_missing_semicolon.tds", "TDS-P0002"),
    ("invalid_func_missing_end.tds", "TDS-P0002"),
    ("invalid_func_param_missing_type.tds", "TDS-P0002"),
    ("invalid_generic_angle_brackets.tds", "TDS-P0001"),
    ("invalid_match_reserved.tds", "TDS-P0003"),
    ("invalid_record_const_field.tds", "TDS-P0006"),
    ("invalid_record_missing_colon.tds", "TDS-P0002"),
    ("invalid_security_missing_name.tds", "TDS-P0003"),
    ("invalid_security_param_not_literal.tds", "TDS-P0007"),
    ("invalid_stmt_missing_semicolon.tds", "TDS-P0002"),
    ("invalid_unit_var_missing_type.tds", "TDS-P0006"),
    ("invalid_unsafe_fn_missing_name.tds", "TDS-P0001"),
    ("invalid_when_expr_missing_otherwise.tds", "TDS-P0002"),
];

fn project_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
        .join("..")
}

fn corpus_dir() -> PathBuf {
    project_root()
        .join("tests")
        .join("conformance")
        .join("syntax")
}

fn parse(source: &str) -> tds_parser::ParseResult {
    let lexed = lex(source);
    assert!(
        lexed.diagnostics.is_empty(),
        "the conformance corpus must be lexically well-formed: {:?}",
        lexed.diagnostics
    );
    Parser::new(lexed.tokens).parse_unit_file()
}

#[test]
fn every_valid_case_parses() {
    let dir = corpus_dir();
    let mut files: Vec<PathBuf> = fs::read_dir(&dir)
        .expect("the corpus directory exists")
        .filter_map(|entry| entry.ok().map(|entry| entry.path()))
        .filter(|path| {
            path.file_name()
                .and_then(|name| name.to_str())
                .map(|name| name.starts_with("valid_") && name.ends_with(".tds"))
                .unwrap_or(false)
        })
        .collect();
    files.sort();
    assert!(!files.is_empty(), "no valid cases found in {}", dir.display());

    for file in files {
        let source = fs::read_to_string(&file).expect("the case is readable");
        let result = parse(&source);
        assert!(
            result.is_ok(),
            "{} must parse, but got: {:#?}",
            file.display(),
            result.diagnostics
        );
        assert!(
            result.unit.is_some(),
            "{} must produce a unit",
            file.display()
        );
    }
}

#[test]
fn every_invalid_case_is_rejected_with_the_expected_code() {
    let dir = corpus_dir();
    for (name, expected_code) in EXPECTED_CODES {
        let file = dir.join(name);
        let source = fs::read_to_string(&file)
            .unwrap_or_else(|err| panic!("cannot read {}: {}", file.display(), err));
        let result = parse(&source);
        assert!(
            !result.is_ok(),
            "{} must be rejected, but it parsed cleanly",
            file.display()
        );
        let codes: Vec<&str> = result
            .diagnostics
            .iter()
            .map(|diagnostic| diagnostic.code)
            .collect();
        assert!(
            codes.contains(expected_code),
            "{} must be diagnosed with {}, but got {:?} ({:#?})",
            file.display(),
            expected_code,
            codes,
            result.diagnostics
        );
    }
}

#[test]
fn the_expected_code_table_covers_the_whole_corpus() {
    let dir = corpus_dir();
    let mut invalid: Vec<String> = fs::read_dir(&dir)
        .expect("the corpus directory exists")
        .filter_map(|entry| entry.ok().map(|entry| entry.path()))
        .filter_map(|path| path.file_name().and_then(|n| n.to_str()).map(String::from))
        .filter(|name| name.starts_with("invalid_") && name.ends_with(".tds"))
        .collect();
    invalid.sort();

    let mut expected: Vec<String> = EXPECTED_CODES
        .iter()
        .map(|(name, _)| name.to_string())
        .collect();
    expected.sort();

    assert_eq!(
        invalid, expected,
        "every invalid_*.tds case needs an expected diagnostic code, and every expected \
         code must name a case that exists"
    );
}

#[test]
fn every_example_parses() {
    let examples = project_root().join("examples");
    let mut files: Vec<PathBuf> = fs::read_dir(&examples)
        .expect("the examples directory exists")
        .filter_map(|entry| entry.ok().map(|entry| entry.path()))
        .filter(|path| path.extension().and_then(|ext| ext.to_str()) == Some("tds"))
        .collect();
    files.sort();
    assert!(!files.is_empty());

    for file in files {
        let source = fs::read_to_string(&file).expect("the example is readable");
        let result = parse(&source);
        assert!(
            result.is_ok(),
            "{} must parse, but got: {:#?}",
            file.display(),
            result.diagnostics
        );
    }
}
