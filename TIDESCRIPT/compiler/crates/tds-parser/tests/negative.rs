//! The migrated negative grammar corpus (M2).
//!
//! `tests/grammar/negative/` was the Python prototype's own corpus. It is
//! migrated here so that the Rust parser — not the retired prototype — is
//! what guards these mistakes.
//!
//! Some of the cases are *lexical* (a malformed literal), some are *syntactic*
//! (a missing `end`, a chained comparison). Each case therefore names the
//! family it expects: `TDS-L` for the lexer, `TDS-P` for the parser.

use std::fs;
use std::path::{Path, PathBuf};

use tds_lexer::lex;
use tds_parser::Parser;

/// The diagnostic code each negative case must produce, and where it comes
/// from: `L` = the lexer, `P` = the parser.
const EXPECTED_CODES: &[(&str, &str, &str)] = &[
    ("assignment_in_condition.tds", "TDS-P0001", "P"),
    ("bad_float.tds", "TDS-L0005", "L"),
    ("chained_comparison.tds", "TDS-P0005", "P"),
    ("double_end_chain.tds", "TDS-P0001", "P"),
    ("missing_end.tds", "TDS-P0002", "P"),
    ("multiline_text.tds", "TDS-L0002", "L"),
    ("reserved_keyword.tds", "TDS-P0003", "P"),
];

fn negative_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
        .join("..")
        .join("tests")
        .join("grammar")
        .join("negative")
}

#[test]
fn every_negative_case_is_rejected_with_the_expected_code() {
    let dir = negative_dir();
    for (name, expected_code, family) in EXPECTED_CODES {
        let file = dir.join(name);
        let source = fs::read_to_string(&file)
            .unwrap_or_else(|err| panic!("cannot read {}: {}", file.display(), err));

        let lexed = lex(&source);
        let codes: Vec<&str> = lexed
            .diagnostics
            .iter()
            .map(|diagnostic| diagnostic.code)
            .collect();

        match *family {
            "L" => {
                assert!(
                    codes.contains(expected_code),
                    "{} must be rejected by the lexer with {}, but got {:?}",
                    file.display(),
                    expected_code,
                    codes
                );
            }
            "P" => {
                assert!(
                    codes.is_empty(),
                    "{} must be lexically well-formed, but the lexer reported {:?}",
                    file.display(),
                    codes
                );
                let parsed = Parser::new(lexed.tokens).parse_unit_file();
                let syntax_codes: Vec<&str> = parsed
                    .diagnostics
                    .iter()
                    .map(|diagnostic| diagnostic.code)
                    .collect();
                assert!(
                    syntax_codes.contains(expected_code),
                    "{} must be rejected by the parser with {}, but got {:?} ({:#?})",
                    file.display(),
                    expected_code,
                    syntax_codes,
                    parsed.diagnostics
                );
            }
            other => panic!("unknown diagnostic family `{}`", other),
        }
    }
}

#[test]
fn the_expected_code_table_covers_the_whole_corpus() {
    let dir = negative_dir();
    let mut files: Vec<String> = fs::read_dir(&dir)
        .expect("the negative directory exists")
        .filter_map(|entry| entry.ok().map(|entry| entry.path()))
        .filter_map(|path| path.file_name().and_then(|n| n.to_str()).map(String::from))
        .filter(|name| name.ends_with(".tds"))
        .collect();
    files.sort();

    let mut expected: Vec<String> = EXPECTED_CODES
        .iter()
        .map(|(name, _, _)| name.to_string())
        .collect();
    expected.sort();

    assert_eq!(
        files, expected,
        "every negative case needs an expected diagnostic code, and every expected code \
         must name a case that exists"
    );
}
