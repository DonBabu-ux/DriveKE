//! End-to-end CLI tests for `tide` (M2).
//!
//! These tests run the real binary as a subprocess, so they prove the
//! executable works — not merely that its internal functions do.
//!
//! They also pin the honesty rules of the M2 milestone: commands that belong
//! to later milestones must say so and must not pretend to succeed.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn tide() -> Command {
    Command::new(env!("CARGO_BIN_EXE_tide"))
}

fn temp_dir(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "tide-cli-{}-{}-{}",
        name,
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    fs::create_dir_all(&dir).expect("temp directory");
    dir
}

fn run_in(directory: &Path, args: &[&str]) -> Output {
    tide()
        .args(args)
        .current_dir(directory)
        .output()
        .expect("the tide binary runs")
}

fn stdout(output: &Output) -> String {
    String::from_utf8_lossy(&output.stdout).into_owned()
}

fn stderr(output: &Output) -> String {
    String::from_utf8_lossy(&output.stderr).into_owned()
}

#[test]
fn version_is_honest_about_the_milestone() {
    let output = tide().arg("--version").output().expect("tide runs");
    assert!(output.status.success());
    let text = stdout(&output);
    assert!(text.contains("tide 0.1.0"), "{}", text);
    assert!(
        text.contains("no TideScript program can be compiled or run yet"),
        "the version banner must state the real M1 status: {}",
        text
    );
}

#[test]
fn help_lists_the_fixed_command_surface() {
    let output = tide().arg("help").output().expect("tide runs");
    assert!(output.status.success());
    let text = stdout(&output);
    // D85 fixed the surface: build / run / check / test / fmt / doc / emit.
    for command in ["build", "run", "check", "test", "fmt", "doc", "emit"] {
        assert!(
            text.contains(command),
            "`tide help` must mention `{}`: {}",
            command,
            text
        );
    }
}

#[test]
fn check_accepts_a_valid_source_file() {
    let dir = temp_dir("valid");
    let source = dir.join("main.tds");
    fs::write(
        &source,
        "unit app.main;\n\nbring core.console;\n\nfn main() -> Void do\n    console.print(\"hi\");\nend\n",
    )
    .unwrap();

    let output = run_in(&dir, &["check", "main.tds"]);
    assert!(
        output.status.success(),
        "check failed: {}{}",
        stdout(&output),
        stderr(&output)
    );
    let text = stdout(&output);
    assert!(text.contains("check passed for 1 file(s)"), "{}", text);
    assert!(
        text.contains("skipped checks: ownership/borrows"),
        "check must state what it does not do: {}",
        text
    );

    fs::remove_dir_all(&dir).ok();
}
#[test]
fn check_reports_lexical_errors_with_a_stable_code() {
    let dir = temp_dir("invalid");
    fs::write(
        dir.join("bad.tds"),
        "unit app.bad;\nfn main() -> Void do\n    var x := \"unterminated;\nend\n",
    )
    .unwrap();

    let output = run_in(&dir, &["check", "bad.tds"]);
    assert_eq!(output.status.code(), Some(1));
    let text = stderr(&output);
    assert!(text.contains("TDS-L0002"), "{}", text);
    assert!(text.contains("unterminated text literal"), "{}", text);
    assert!(text.contains("bad.tds:3:14"), "{}", text);

    fs::remove_dir_all(&dir).ok();
}

#[test]
fn emit_tokens_prints_the_token_stream() {
    let dir = temp_dir("emit");
    fs::write(dir.join("main.tds"), "unit app.main;\n").unwrap();

    let output = run_in(&dir, &["emit", "tokens", "main.tds"]);
    assert!(output.status.success());
    let text = stdout(&output);
    assert!(text.contains("KEYWORD"), "{}", text);
    assert!(text.contains("unit"), "{}", text);
    assert!(text.contains("IDENT"), "{}", text);
    assert!(text.contains("app"), "{}", text);

    fs::remove_dir_all(&dir).ok();
}

#[test]
fn later_milestone_commands_refuse_to_run() {
    for command in ["build", "run", "test", "fmt", "doc"] {
        let output = tide().arg(command).output().expect("tide runs");
        assert_eq!(
            output.status.code(),
            Some(2),
            "`tide {}` must exit with the not-implemented code",
            command
        );
        let text = stderr(&output);
        assert!(
            text.contains("not implemented yet"),
            "`tide {}` must say it is not implemented: {}",
            command,
            text
        );
        assert!(
            text.contains("current implementation delivers the lexer, the parser and foundational semantic analysis only"),
            "`tide {}` must state the real milestone status: {}",
            command,
            text
        );
    }
}

#[test]
fn unknown_commands_fail_with_a_diagnostic() {
    let output = tide().arg("nonsense").output().expect("tide runs");
    assert_eq!(output.status.code(), Some(1));
    assert!(stderr(&output).contains("unknown command `nonsense`"));
}

#[test]
fn check_without_sources_fails_honestly() {
    let dir = temp_dir("empty");
    let output = run_in(&dir, &["check"]);
    assert_eq!(output.status.code(), Some(1));
    assert!(stderr(&output).contains("no .tds files found"));

    fs::remove_dir_all(&dir).ok();
}

#[test]
fn check_discovers_sources_and_reads_the_manifest() {
    let dir = temp_dir("project");
    fs::create_dir_all(dir.join("src")).unwrap();
    fs::write(dir.join("src/main.tds"), "unit app.main;\n").unwrap();
    fs::write(
        dir.join("tide.toml"),
        "[package]\nname = \"demo\"\nversion = \"0.1.0\"\nentry = \"app.main\"\n\n[dependencies]\ncore = \"0.2.0\"\n",
    )
    .unwrap();

    let output = run_in(&dir, &["check"]);
    assert!(
        output.status.success(),
        "check failed: {}{}",
        stdout(&output),
        stderr(&output)
    );
    let text = stdout(&output);
    assert!(text.contains("check passed for 1 file(s)"), "{}", text);
    assert!(text.contains("entry unit: app.main"), "{}", text);
    assert!(text.contains("dependency: core = 0.2.0"), "{}", text);

    fs::remove_dir_all(&dir).ok();
}

#[test]
fn a_broken_manifest_is_reported_as_a_warning() {
    let dir = temp_dir("bad-manifest");
    fs::write(dir.join("main.tds"), "unit app.main;\n").unwrap();
    fs::write(dir.join("tide.toml"), "[package\nname = \"x\"\n").unwrap();

    let output = run_in(&dir, &["check"]);
    // The manifest problem is a warning: the syntax check still runs.
    assert!(output.status.success());
    assert!(stderr(&output).contains("warning:"), "{}", stderr(&output));
    assert!(stderr(&output).contains("unterminated table header"), "{}", stderr(&output));

    fs::remove_dir_all(&dir).ok();
}

#[test]
fn check_reports_syntax_errors_with_a_stable_code() {
    let dir = temp_dir("syntax-error");
    // A missing `;` after the local binding.
    fs::write(
        dir.join("bad.tds"),
        "unit app.bad;\nfn main() -> Void do\n    var x := 1\nend\n",
    )
    .unwrap();

    let output = run_in(&dir, &["check", "bad.tds"]);
    assert_eq!(output.status.code(), Some(1));
    let text = stderr(&output);
    assert!(text.contains("TDS-P0002"), "{}", text);
    assert!(text.contains("bad.tds:4:1"), "{}", text);

    fs::remove_dir_all(&dir).ok();
}

#[test]
fn check_reports_every_error_in_a_file_not_just_the_first() {
    let dir = temp_dir("many-errors");
    fs::write(
        dir.join("bad.tds"),
        "unit app.bad;\nfn main() -> Void do\n    var x := 1\n    1 = 2;\n    when a == b == c do\n        stop;\n    end\nend\n",
    )
    .unwrap();

    let output = run_in(&dir, &["check", "bad.tds"]);
    assert_eq!(output.status.code(), Some(1));
    let text = stderr(&output);
    assert!(text.contains("TDS-P0002"), "{}", text);
    assert!(text.contains("TDS-P0004"), "{}", text);
    assert!(text.contains("TDS-P0005"), "{}", text);

    fs::remove_dir_all(&dir).ok();
}

#[test]
fn emit_ast_prints_the_parsed_tree() {
    let dir = temp_dir("emit-ast");
    fs::write(
        dir.join("main.tds"),
        "unit app.main;\n\nfn add(a: Int32, b: Int32) -> Int32 do\n    give a + b;\nend\n",
    )
    .unwrap();

    let output = run_in(&dir, &["emit", "ast", "main.tds"]);
    assert!(
        output.status.success(),
        "emit ast failed: {}{}",
        stdout(&output),
        stderr(&output)
    );
    let text = stdout(&output);
    assert!(text.contains("(unit app main"), "{}", text);
    assert!(text.contains("(fn add"), "{}", text);
    assert!(text.contains("(param a Int32)"), "{}", text);
    assert!(text.contains("(+ a b)"), "{}", text);

    fs::remove_dir_all(&dir).ok();
}

#[test]
fn emit_ast_refuses_to_print_a_broken_tree() {
    let dir = temp_dir("emit-ast-bad");
    fs::write(dir.join("bad.tds"), "unit app.bad;\nfn main() -> Void do\nend\n").unwrap();

    // The file above is valid, so `emit ast` succeeds.
    let output = run_in(&dir, &["emit", "ast", "bad.tds"]);
    assert!(output.status.success(), "{}", stderr(&output));

    fs::write(dir.join("bad.tds"), "unit app.bad;\nfn main() -> Void do\n    var x := ;\nend\n").unwrap();
    let output = run_in(&dir, &["emit", "ast", "bad.tds"]);
    assert_eq!(output.status.code(), Some(1));
    assert!(stderr(&output).contains("TDS-P"), "{}", stderr(&output));

    fs::remove_dir_all(&dir).ok();
}

#[test]
fn emit_rejects_unknown_subcommands() {
    let output = tide().args(["emit", "nonsense"]).output().expect("tide runs");
    assert_eq!(output.status.code(), Some(1));
    assert!(stderr(&output).contains("unknown `tide emit` subcommand"));
}


#[test]
fn check_reports_semantic_errors_with_a_stable_code() {
    let dir = temp_dir("semantic-error");
    fs::write(
        dir.join("main.tds"),
        "unit app.main;\nfn main() -> Void do\n    missing();\nend\n",
    )
    .unwrap();

    let output = run_in(&dir, &["check", "main.tds"]);
    assert_eq!(output.status.code(), Some(1));
    let text = stderr(&output);
    assert!(text.contains("TDS-T0017"), "{}", text);
    assert!(text.contains("unknown identifier `missing`"), "{}", text);

    fs::remove_dir_all(&dir).ok();
}
