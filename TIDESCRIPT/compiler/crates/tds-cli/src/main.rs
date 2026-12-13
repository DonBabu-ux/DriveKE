//! `tide` — the TideScript command-line interface.
//!
//! **M1 status: the CLI lexes; it does not compile.** The command surface was
//! fixed in M0.6 (D85). Commands that belong to later milestones report that
//! they are not implemented yet — with the milestone that owns them — instead
//! of pretending to work.

mod commands;
mod discover;
mod manifest;

use std::process::ExitCode;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    commands::run(&args)
}
