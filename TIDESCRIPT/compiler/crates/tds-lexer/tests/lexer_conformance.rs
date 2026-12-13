//! Lexer conformance tests (M1).
//!
//! These tests bind the Rust lexer to the *specification* and to the
//! repository's source corpus:
//!
//! * every `.tds` file in `examples/` and in the syntax conformance corpus
//!   must lex without a lexical diagnostic (the corpus is about *syntax*, so
//!   even the intentionally invalid files must be lexically well-formed);
//! * the Rust keyword registry must agree with `specification/SYNTAX.md`;
//! * it must also agree with the retired Python prototype, so the two
//!   implementations cannot drift apart silently.

use std::fs;
use std::path::{Path, PathBuf};

use tds_lexer::{
    lex, Keyword, TokenKind, ACTIVE_KEYWORDS, ALL_OPERATORS, ALL_PUNCTUATION, RESERVED_KEYWORDS,
};

fn project_root() -> PathBuf {
    // compiler/crates/tds-lexer -> TIDESCRIPT/
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
        .join("..")
}

fn tds_files(directory: &Path) -> Vec<PathBuf> {
    let mut files: Vec<PathBuf> = fs::read_dir(directory)
        .unwrap_or_else(|err| panic!("cannot read {}: {}", directory.display(), err))
        .filter_map(|entry| entry.ok().map(|entry| entry.path()))
        .filter(|path| path.extension().and_then(|ext| ext.to_str()) == Some("tds"))
        .collect();
    files.sort();
    files
}

#[test]
fn every_example_lexes_without_errors() {
    let examples = project_root().join("examples");
    let files = tds_files(&examples);
    assert!(!files.is_empty(), "no examples found in {}", examples.display());

    for file in files {
        let source = fs::read_to_string(&file).expect("example is readable");
        let result = lex(&source);
        assert!(
            result.diagnostics.is_empty(),
            "{}: {:?}",
            file.display(),
            result.diagnostics
        );
    }
}

#[test]
fn every_conformance_case_is_lexically_well_formed() {
    let corpus = project_root().join("tests").join("conformance").join("syntax");
    let files = tds_files(&corpus);
    assert!(!files.is_empty(), "no conformance cases found");

    for file in files {
        let source = fs::read_to_string(&file).expect("case is readable");
        let result = lex(&source);
        assert!(
            result.diagnostics.is_empty(),
            "{}: {:?}",
            file.display(),
            result.diagnostics
        );
    }
}

#[test]
fn lexing_is_deterministic() {
    let source = "unit app.main;\n\nfn main() -> Void do\n    console.print(\"hi\");\nend\n";
    let first = lex(source);
    let second = lex(source);
    assert_eq!(first.tokens, second.tokens);
    assert_eq!(first.diagnostics, second.diagnostics);
}

#[test]
fn keyword_registry_matches_the_specification() {
    let spec = fs::read_to_string(project_root().join("specification").join("SYNTAX.md"))
        .expect("SYNTAX.md is readable");

    for keyword in ACTIVE_KEYWORDS.iter().chain(RESERVED_KEYWORDS.iter()) {
        let spelling = keyword.as_str();
        assert!(
            spec.contains(&format!("`{}`", spelling)),
            "keyword `{}` is missing from specification/SYNTAX.md",
            spelling
        );
    }

    assert!(
        spec.contains("Count: **42 active keywords, 5 reserved.**"),
        "the keyword count line in SYNTAX.md no longer matches the registry"
    );
}

#[test]
fn keyword_registry_matches_the_python_prototype() {
    let prototype =
        fs::read_to_string(project_root().join("tests").join("grammar").join("check_grammar.py"))
            .expect("prototype is readable");

    let python_active = parse_python_set(&prototype, "ACTIVE_KEYWORDS");
    let python_reserved = parse_python_set(&prototype, "RESERVED_KEYWORDS");

    let rust_active: Vec<&str> = ACTIVE_KEYWORDS.iter().map(|k| k.as_str()).collect();
    let rust_reserved: Vec<&str> = RESERVED_KEYWORDS.iter().map(|k| k.as_str()).collect();

    assert_eq!(
        sorted(&rust_active),
        sorted(&python_active),
        "the Rust and Python keyword registries disagree (active)"
    );
    assert_eq!(
        sorted(&rust_reserved),
        sorted(&python_reserved),
        "the Rust and Python keyword registries disagree (reserved)"
    );
}

#[test]
fn reserved_keywords_are_reported_as_reserved() {
    for &keyword in RESERVED_KEYWORDS.iter() {
        assert!(keyword.is_reserved());
        assert_eq!(
            Keyword::from_str(keyword.as_str()),
            Some(keyword),
            "{}",
            keyword.as_str()
        );
    }
}

fn parse_python_set(source: &str, name: &str) -> Vec<String> {
    let start = source
        .find(&format!("{} = {{", name))
        .unwrap_or_else(|| panic!("{} not found in the prototype", name));
    let rest = &source[start..];
    let end = rest.find('}').expect("set is closed");
    let body = &rest[rest.find('{').unwrap() + 1..end];
    body.split(',')
        .filter_map(|entry| {
            let entry = entry.trim();
            let inner = entry.strip_prefix('"')?.strip_suffix('"')?;
            Some(inner.to_string())
        })
        .collect()
}

fn sorted<T: AsRef<str>>(values: &[T]) -> Vec<String> {
    let mut values: Vec<String> = values.iter().map(|value| value.as_ref().to_string()).collect();
    values.sort();
    values
}

// ---------------------------------------------------------------------------
// Spec-fidelity tests: the lexer must match SYNTAX.md mechanically.
// ---------------------------------------------------------------------------

fn spec_text() -> String {
    fs::read_to_string(project_root().join("specification").join("SYNTAX.md"))
        .expect("SYNTAX.md is readable")
}

/// The text of one `##`/`###` section, from its heading up to the next one.
fn section<'a>(spec: &'a str, heading: &str) -> &'a str {
    let start = spec
        .find(heading)
        .unwrap_or_else(|| panic!("heading `{}` not found in SYNTAX.md", heading));
    let rest = &spec[start..];
    let end = rest[heading.len()..]
        .find("\n#")
        .map(|offset| offset + heading.len())
        .unwrap_or(rest.len());
    &rest[..end]
}

#[test]
fn punctuation_inventory_matches_the_specification() {
    let spec = spec_text();
    let lexical = section(&spec, "## 15. Semicolons");
    let line = lexical
        .lines()
        .find(|line| line.trim_start().starts_with("- Punctuation inventory:"))
        .expect("§15 has a punctuation inventory line");

    let group = line
        .split('`')
        .nth(1)
        .expect("the inventory is written in backticks");
    let symbols: Vec<&str> = group.split_whitespace().collect();

    assert_eq!(
        symbols,
        vec![";", ",", ".", "(", ")", "[", "]", ":", ":=", "=", "->"],
        "the punctuation inventory in SYNTAX.md §15 changed"
    );

    // The first eight symbols are punctuation; `:=`, `=` and `->` are operators.
    let punctuation: Vec<&str> = symbols[..8].to_vec();
    let operators: Vec<&str> = symbols[8..].to_vec();

    let lexer_punctuation: Vec<String> = sorted(
        &ALL_PUNCTUATION
            .iter()
            .map(|punct| punct.as_str())
            .collect::<Vec<_>>(),
    );
    assert_eq!(
        lexer_punctuation,
        sorted(&punctuation.iter().map(|s| s.to_string()).collect::<Vec<_>>()),
        "the lexer's punctuation table does not match SYNTAX.md §15"
    );

    for symbol in punctuation {
        let result = lex(symbol);
        assert!(
            result.diagnostics.is_empty(),
            "`{}` must lex cleanly, got {:?}",
            symbol,
            result.diagnostics
        );
        assert!(
            matches!(result.tokens[0].kind, TokenKind::Punct(_)),
            "`{}` must be punctuation, got {:?}",
            symbol,
            result.tokens[0].kind
        );
    }

    for symbol in operators {
        let result = lex(symbol);
        assert!(
            result.diagnostics.is_empty(),
            "`{}` must lex cleanly, got {:?}",
            symbol,
            result.diagnostics
        );
        assert!(
            matches!(result.tokens[0].kind, TokenKind::Operator(_)),
            "`{}` must be an operator, got {:?}",
            symbol,
            result.tokens[0].kind
        );
    }
}

#[test]
fn every_operator_appears_in_the_precedence_table() {
    let spec = spec_text();
    // The markdown table escapes the pipe character as `\|`.
    let table = section(&spec, "### 6.1 Precedence table").replace('\\', "");
    let lexical = section(&spec, "## 15. Semicolons").replace('\\', "");

    for op in ALL_OPERATORS {
        let spelling = op.as_str();
        assert!(
            table.contains(spelling) || lexical.contains(spelling),
            "operator `{}` is not mentioned in SYNTAX.md §6.1/§15",
            spelling
        );
    }
}

#[test]
fn every_numeric_form_in_the_specification_lexes_correctly() {
    let spec = spec_text();
    let numeric = section(&spec, "### 8.4 Numeric literals");

    // The examples of SYNTAX.md §8.4, with the expected token kind.
    let examples: [(&str, TokenKind); 11] = [
        ("0", TokenKind::IntLit),
        ("42", TokenKind::IntLit),
        ("1_000_000", TokenKind::IntLit),
        ("0xFF", TokenKind::IntLit),
        ("0xDEAD_beef", TokenKind::IntLit),
        ("0b1010_1010", TokenKind::IntLit),
        ("0o755", TokenKind::IntLit),
        ("3.14", TokenKind::FloatLit),
        ("1.0e-9", TokenKind::FloatLit),
        ("1e3", TokenKind::FloatLit),
        ("1_000.5", TokenKind::FloatLit),
    ];

    for (literal, expected_kind) in examples {
        assert!(
            numeric.contains(literal),
            "the example `{}` is no longer in SYNTAX.md §8.4",
            literal
        );
        let result = lex(literal);
        assert!(
            result.diagnostics.is_empty(),
            "`{}` must lex cleanly, got {:?}",
            literal,
            result.diagnostics
        );
        assert_eq!(
            result.tokens[0].kind, expected_kind,
            "`{}` has the wrong token kind",
            literal
        );
    }
}

#[test]
fn every_escape_sequence_in_the_specification_is_supported() {
    let spec = spec_text();
    let literals = section(&spec, "### 8.5 Text and character literals");

    // SYNTAX.md §8.5: \n \t \r \0 \\ \" \' \u{…}
    let escapes: [(&str, &str); 8] = [
        ("\\n", "\n"),
        ("\\t", "\t"),
        ("\\r", "\r"),
        ("\\0", "\0"),
        ("\\\\", "\\"),
        ("\\\"", "\""),
        ("\\'", "'"),
        ("\\u{1F600}", "\u{1F600}"),
    ];

    for (escape, decoded) in escapes {
        assert!(
            literals.contains(escape),
            "the escape `{}` is no longer listed in SYNTAX.md §8.5",
            escape
        );
        let source = format!("\"a{}b\"", escape);
        let result = lex(&source);
        assert!(
            result.diagnostics.is_empty(),
            "the escape `{}` must lex cleanly, got {:?}",
            escape,
            result.diagnostics
        );
        let token = &result.tokens[0];
        assert_eq!(token.kind, TokenKind::TextLit);
        let value = tds_lexer::lexer::decode_text_literal(&token.text).expect("escape decodes");
        assert_eq!(value, format!("a{}b", decoded));
    }
}

#[test]
fn the_identifier_rule_matches_the_specification() {
    let spec = spec_text();
    let identifiers = section(&spec, "### 8.1 Identifiers");
    assert!(
        identifiers.contains("[A-Za-z_][A-Za-z0-9_]*"),
        "the identifier rule changed in SYNTAX.md §8.1"
    );

    // Every accepted spelling.
    for name in ["a", "Z", "_", "_private", "app", "main2", "x_1_y"] {
        let result = lex(name);
        assert!(
            result.diagnostics.is_empty(),
            "`{}` must lex cleanly, got {:?}",
            name,
            result.diagnostics
        );
        assert_eq!(result.tokens[0].kind, TokenKind::Ident);
    }

    // Rejected: non-ASCII (D80), and a leading digit is a number, not a name.
    for name in ["héllo", "naïve", "变量"] {
        let result = lex(name);
        assert!(
            !result.diagnostics.is_empty(),
            "`{}` must be rejected (ASCII-only identifiers)",
            name
        );
    }
}

#[test]
fn the_comment_forms_match_the_specification() {
    let spec = spec_text();
    let comments = section(&spec, "## 4. Comments");

    // §4: `// line`, `/// line` (doc), `/* … */` (nesting).
    assert!(comments.contains("`// line`"));
    assert!(comments.contains("`/// line`"));
    assert!(comments.contains("nests"));

    // A plain line comment is trivia; a doc comment is retained for tooling.
    let result = lex("// trivia\n/// doc\nunit x;");
    assert!(result.diagnostics.is_empty());
    let docs: Vec<_> = result
        .tokens
        .iter()
        .filter(|token| token.kind == TokenKind::DocComment)
        .collect();
    assert_eq!(docs.len(), 1, "exactly one doc comment is retained");
    assert!(docs[0].text.starts_with("///"));

    // Block comments nest.
    assert!(lex("/* a /* b */ c */ unit x;").diagnostics.is_empty());
}

#[test]
fn no_type_suffixes_exist() {
    // SYNTAX.md §8.4: "There are no type suffixes (`42i64` does not exist)."
    let spec = spec_text();
    assert!(section(&spec, "### 8.4 Numeric literals").contains("42i64"));

    let result = lex("42i64");
    assert!(
        !result.diagnostics.is_empty(),
        "a numeric literal with a type suffix must be rejected"
    );
}

#[test]
fn predeclared_identifiers_are_not_keywords() {
    // SYNTAX.md §8.6: the prelude type names are *predeclared identifiers*,
    // resolved by the type checker (M3) — the lexer must lex them as ordinary
    // identifiers, not as keywords.
    let spec = spec_text();
    let predeclared = section(&spec, "### 8.6 Predeclared identifiers");
    assert!(
        predeclared.contains("`Void` `Bool` `Text` `Char`"),
        "the predeclared identifier list changed in SYNTAX.md §8.6"
    );

    for name in [
        "Void", "Bool", "Text", "Char", "Int8", "Int16", "Int32", "Int64", "UInt8", "UInt16",
        "UInt32", "UInt64", "Float32", "Float64", "Dynamic", "Option", "Result", "Array", "List",
        "Map", "Set",
    ] {
        let result = lex(name);
        assert!(
            result.diagnostics.is_empty(),
            "`{}` must lex cleanly, got {:?}",
            name,
            result.diagnostics
        );
        assert_eq!(
            result.tokens[0].kind,
            TokenKind::Ident,
            "`{}` must be an identifier, not a keyword",
            name
        );
    }
}
