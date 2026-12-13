//! The `tide` subcommands (M1).
//!
//! The command surface is fixed by D85: `build`, `run`, `check`, `test`,
//! `fmt`, `doc`, `emit`. In M1 only the lexical half is implemented:
//!
//! | Command | M1 behaviour |
//! |---|---|
//! | `check` | lexes the given sources (or every discovered `.tds` file) and reports lexical diagnostics. Parsing and type checking are **not** implemented yet. |
//! | `emit tokens` | prints the token stream of a source file. |
//! | `build`, `run`, `test`, `fmt`, `doc` | report honestly that they are not implemented yet, naming the milestone that owns them. |

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use tds_lexer::{lex, TokenKind};

use crate::discover::discover_sources;
use crate::manifest::{Manifest, Value};

/// Exit code used for "this command exists but is not implemented yet".
pub const EXIT_NOT_IMPLEMENTED: u8 = 2;
/// Exit code used when diagnostics were reported.
pub const EXIT_DIAGNOSTICS: u8 = 1;

const VERSION: &str = env!("CARGO_PKG_VERSION");

/// Run the CLI with the given arguments (excluding the program name).
pub fn run(args: &[String]) -> ExitCode {
    let Some(command) = args.first() else {
        print_help();
        return ExitCode::SUCCESS;
    };

    match command.as_str() {
        "-h" | "--help" | "help" => {
            print_help();
            ExitCode::SUCCESS
        }
        "-V" | "--version" | "version" => {
            println!("tide {}", VERSION);
            println!(
                "TideScript compiler CLI — milestone M1 (lexer only); no TideScript program can be compiled or run yet."
            );
            ExitCode::SUCCESS
        }
        "check" => command_check(&args[1..]),
        "emit" => command_emit(&args[1..]),
        "build" => not_implemented("build", "M3/M4 (typed IR, bytecode, VM)"),
        "run" => not_implemented("run", "M4 (the TideScript VM)"),
        "test" => not_implemented("test", "M5 (test runner and conformance harness)"),
        "fmt" => not_implemented("fmt", "M5 (formatter)"),
        "doc" => not_implemented("doc", "M5 (documentation generator)"),
        other => {
            eprintln!("error: unknown command `{}`", other);
            eprintln!("run `tide help` for the list of commands");
            ExitCode::from(EXIT_DIAGNOSTICS)
        }
    }
}

fn print_help() {
    println!("tide {} — TideScript compiler CLI (M1: lexer only)", VERSION);
    println!();
    println!("Usage: tide <command> [options]");
    println!();
    println!("Commands:");
    println!("  check [paths…]    Lex the given sources (or all discovered .tds files)");
    println!("  emit tokens FILE  Print the token stream of FILE");
    println!("  build             Not implemented yet — planned for M3/M4");
    println!("  run               Not implemented yet — planned for M4");
    println!("  test              Not implemented yet — planned for M5");
    println!("  fmt               Not implemented yet — planned for M5");
    println!("  doc               Not implemented yet — planned for M5");
    println!("  help              Show this message");
    println!("  --version         Show the version");
    println!();
    println!("Project manifest: tide.toml (see specification/TOOLCHAIN.md)");
}

fn not_implemented(command: &str, milestone: &str) -> ExitCode {
    eprintln!(
        "error: `tide {}` is not implemented yet — it is planned for {}.",
        command, milestone
    );
    eprintln!(
        "The M1 milestone delivers the lexer only; no TideScript program can be compiled or run yet."
    );
    ExitCode::from(EXIT_NOT_IMPLEMENTED)
}

fn command_emit(args: &[String]) -> ExitCode {
    let Some(subcommand) = args.first() else {
        eprintln!("error: `tide emit` needs a subcommand (`tokens`)");
        return ExitCode::from(EXIT_DIAGNOSTICS);
    };
    if subcommand != "tokens" {
        eprintln!(
            "error: unknown `tide emit` subcommand `{}` (only `tokens` exists in M1)",
            subcommand
        );
        return ExitCode::from(EXIT_DIAGNOSTICS);
    }
    let Some(path) = args.get(1) else {
        eprintln!("error: `tide emit tokens` needs a file");
        return ExitCode::from(EXIT_DIAGNOSTICS);
    };

    let source = match std::fs::read_to_string(path) {
        Ok(source) => source,
        Err(err) => {
            eprintln!("error: cannot read {}: {}", path, err);
            return ExitCode::from(EXIT_DIAGNOSTICS);
        }
    };

    let result = lex(&source);
    for diagnostic in &result.diagnostics {
        eprint!("{}", diagnostic.render(path, &source));
    }
    for token in &result.tokens {
        if token.kind == TokenKind::DocComment {
            continue;
        }
        println!(
            "{:<5} {:>3}:{:<3} {}",
            token.kind.name(),
            token.span.start.line,
            token.span.start.col,
            token.text
        );
    }
    if result.diagnostics.is_empty() {
        ExitCode::SUCCESS
    } else {
        ExitCode::from(EXIT_DIAGNOSTICS)
    }
}

fn command_check(args: &[String]) -> ExitCode {
    let manifest = load_manifest(Path::new("tide.toml"));

    let paths = if args.is_empty() {
        match discover_sources(Path::new(".")) {
            Ok(paths) => paths,
            Err(err) => {
                eprintln!("error: cannot scan the current directory: {}", err);
                return ExitCode::from(EXIT_DIAGNOSTICS);
            }
        }
    } else {
        args.iter().map(PathBuf::from).collect()
    };

    if paths.is_empty() {
        eprintln!("error: no .tds files found");
        return ExitCode::from(EXIT_DIAGNOSTICS);
    }

    let mut failed = 0usize;
    let mut files = 0usize;
    for path in &paths {
        let source = match std::fs::read_to_string(path) {
            Ok(source) => source,
            Err(err) => {
                eprintln!("error: cannot read {}: {}", path.display(), err);
                failed += 1;
                continue;
            }
        };
        files += 1;
        let result = lex(&source);
        for diagnostic in &result.diagnostics {
            eprint!("{}", diagnostic.render(&path.display().to_string(), &source));
        }
        if !result.diagnostics.is_empty() {
            failed += 1;
        }
    }

    if let Some(manifest) = &manifest {
        match manifest.entry_unit() {
            Some(entry) => println!("entry unit: {}", entry),
            None => println!("entry unit: (not declared in tide.toml — default `app.main`)"),
        }
        for (name, dependency) in &manifest.dependencies {
            let description = match dependency {
                Value::Str(version) => version.clone(),
                other => other
                    .as_table()
                    .and_then(|table| table.get("path"))
                    .and_then(|value| value.as_str())
                    .map(|path| format!("path {}", path))
                    .unwrap_or_else(|| "inline table".to_string()),
            };
            println!("dependency: {} = {}", name, description);
        }
    }

    if failed > 0 {
        eprintln!(
            "error: {} of {} file(s) have lexical errors",
            failed, files
        );
        return ExitCode::from(EXIT_DIAGNOSTICS);
    }

    println!(
        "lexical check passed for {} file(s) — parsing and type checking are not implemented yet (M2/M3).",
        files
    );
    ExitCode::SUCCESS
}

/// Load `tide.toml` if it exists; report problems but do not fail the command.
fn load_manifest(path: &Path) -> Option<Manifest> {
    if !path.exists() {
        return None;
    }
    match Manifest::load(path) {
        Ok(manifest) => Some(manifest),
        Err(err) => {
            eprintln!("warning: {}: {}", path.display(), err);
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unknown_commands_fail() {
        let code = run(&["nonsense".to_string()]);
        assert_eq!(code, ExitCode::from(EXIT_DIAGNOSTICS));
    }

    #[test]
    fn unimplemented_commands_are_reported() {
        for command in ["build", "run", "test", "fmt", "doc"] {
            let code = run(&[command.to_string()]);
            assert_eq!(code, ExitCode::from(EXIT_NOT_IMPLEMENTED));
        }
    }

    #[test]
    fn version_and_help_succeed() {
        assert_eq!(run(&["--version".to_string()]), ExitCode::SUCCESS);
        assert_eq!(run(&["help".to_string()]), ExitCode::SUCCESS);
    }
}
