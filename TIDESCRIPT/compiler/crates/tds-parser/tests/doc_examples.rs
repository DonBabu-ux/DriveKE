//! The documentation-example check, ported to the real parser (M2).
//!
//! Every fenced ` ```tds ` block in every Markdown document under
//! `TIDESCRIPT/` must behave as its document claims:
//!
//! * a block marked `// EXPECT: PARSE FAILURE` must be **rejected**;
//! * a block marked `// CONCEPTUAL` is **skipped** — it shows the shape of a
//!   prelude item, not user-writable source;
//! * every other block must **parse**.
//!
//! This is the Rust replacement for the retired Python checker
//! (`tests/spec/check_doc_examples.py`), which used the prototype parser.
//! A documentation fragment may legitimately be a whole program, a unit
//! item, a function body, or an expression, so each block is tried in those
//! wrapping contexts — in that order.

use std::fs;
use std::path::{Path, PathBuf};

use tds_lexer::lex;
use tds_parser::Parser;

const FAIL_MARK: &str = "// EXPECT: PARSE FAILURE";
const CONCEPTUAL_MARK: &str = "// CONCEPTUAL";

fn project_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
        .join("..")
}

/// Every Markdown document under the project, sorted.
fn markdown_files(root: &Path) -> Vec<PathBuf> {
    let mut out = Vec::new();
    let mut stack = vec![root.to_path_buf()];
    while let Some(dir) = stack.pop() {
        let Ok(entries) = fs::read_dir(&dir) else {
            continue;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            let name = entry.file_name();
            let name = name.to_string_lossy();
            if name == ".git" || name == "__pycache__" || name == "target" {
                continue;
            }
            if path.is_dir() {
                stack.push(path);
            } else if name.ends_with(".md") {
                out.push(path);
            }
        }
    }
    out.sort();
    out
}

/// Extract every fenced `tds` block: (1-based line of the first line of the
/// block, the block's text).
fn extract_blocks(path: &Path) -> Vec<(usize, String)> {
    let Ok(text) = fs::read_to_string(path) else {
        return Vec::new();
    };
    let lines: Vec<&str> = text.lines().collect();
    let mut blocks = Vec::new();
    let mut i = 0;
    while i < lines.len() {
        let trimmed = lines[i].trim();
        let Some(language) = trimmed
            .strip_prefix("```")
            .map(|rest| rest.trim().to_ascii_lowercase())
        else {
            i += 1;
            continue;
        };
        let start = i + 1;
        let mut body = Vec::new();
        i += 1;
        while i < lines.len() && !lines[i].trim().starts_with("```") {
            body.push(lines[i]);
            i += 1;
        }
        if language == "tds" {
            blocks.push((start + 1, body.join("\n")));
        }
        i += 1;
    }
    blocks
}

/// Parse the source; `None` means it parsed, `Some(message)` means it was
/// rejected.
fn parse_error(source: &str) -> Option<String> {
    let lexed = lex(source);
    if let Some(diagnostic) = lexed.diagnostics.first() {
        return Some(diagnostic.message.clone());
    }
    let parsed = Parser::new(lexed.tokens).parse_unit_file();
    if parsed.is_ok() {
        return None;
    }
    Some(
        parsed
            .diagnostics
            .iter()
            .map(|diagnostic| format!("{}: {}", diagnostic.code, diagnostic.message))
            .collect::<Vec<_>>()
            .join("; "),
    )
}

/// The wrapping contexts a documentation fragment may legitimately live in.
fn contexts(source: &str) -> Vec<(&'static str, String)> {
    let mut out = Vec::new();
    let stripped = source.trim();
    if stripped.starts_with("unit ") {
        out.push(("program", source.to_string()));
        return out;
    }
    out.push((
        "unit items",
        format!("unit doc.example;\n\n{}", source),
    ));
    let indented = source
        .lines()
        .map(|line| {
            if line.trim().is_empty() {
                line.to_string()
            } else {
                format!("    {}", line)
            }
        })
        .collect::<Vec<_>>()
        .join("\n");
    out.push((
        "function body",
        format!(
            "unit doc.example;\n\nfn _example() -> Void do\n{}\nend",
            indented
        ),
    ));
    out.push((
        "expression",
        format!("unit doc.example;\n\nconst _value: Int64 := {};\n", stripped),
    ));
    out
}

#[test]
fn every_documentation_example_behaves_as_its_document_claims() {
    let root = project_root();
    let files = markdown_files(&root);
    assert!(!files.is_empty(), "no Markdown documents found");

    let mut failures = Vec::new();
    let mut checked = 0usize;
    let mut skipped = 0usize;

    for file in &files {
        let relative = file.strip_prefix(&root).unwrap_or(file).display().to_string();
        for (line, code) in extract_blocks(file) {
            if code.trim().is_empty() {
                continue;
            }
            checked += 1;
            if code.contains(CONCEPTUAL_MARK) {
                skipped += 1;
                continue;
            }
            if code.contains(FAIL_MARK) {
                if parse_error(&code).is_none() {
                    failures.push(format!(
                        "{}:{} — expected a parse failure, but the block parses",
                        relative, line
                    ));
                }
                continue;
            }
            let mut errors = Vec::new();
            let mut parsed = false;
            for (label, wrapped) in contexts(&code) {
                match parse_error(&wrapped) {
                    None => {
                        parsed = true;
                        break;
                    }
                    Some(message) => errors.push(format!("{}: {}", label, message)),
                }
            }
            if !parsed {
                failures.push(format!(
                    "{}:{} — does not parse in any context: {}",
                    relative,
                    line,
                    errors.join(" | ")
                ));
            }
        }
    }

    assert!(
        checked > 0,
        "no documentation examples were found — the checker is broken"
    );
    assert!(
        skipped > 0,
        "no conceptual examples were found — the checker is broken"
    );
    // The retired Python checker reported 23 blocks with 1 conceptual skip.
    // If the counts move, a document changed and the checker must be
    // reviewed rather than silently accepted.
    assert_eq!(
        checked, 23,
        "the number of documentation examples changed — review this test"
    );
    assert_eq!(
        skipped, 1,
        "the number of conceptual examples changed — review this test"
    );
    assert!(
        failures.is_empty(),
        "{} documentation example(s) do not match the grammar:\n  {}",
        failures.len(),
        failures.join("\n  ")
    );
}
