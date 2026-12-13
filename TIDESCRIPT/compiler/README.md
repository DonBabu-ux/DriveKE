# TideScript compiler workspace (M1)

The Rust implementation of the TideScript toolchain.

| | |
|---|---|
| **Milestone** | M1 — compiler foundation |
| **Status** | The **lexer** and the **`tide` CLI** are IMPLEMENTED and TESTED. There is no parser, no type checker, and no VM. |
| **Dependencies** | none — `std` only (project rule 9) |
| **Toolchain** | Rust 1.70+ (developed and verified against 1.100.1) |

## Crates

| Crate | What it is | Status |
|---|---|---|
| `tds-lexer` | The lexer: implements `specification/SYNTAX.md` §8 (lexical rules) exactly, with precise spans and the `TDS-L0001`…`TDS-L0009` diagnostic family. | IMPLEMENTED, TESTED |
| `tds-cli` | The `tide` binary: `check` (lexical check) and `emit tokens` work; `build`, `run`, `test`, `fmt`, `doc` exist in the fixed surface (D85) but refuse to run and name their milestone. Also holds `.tds` discovery and the `tide.toml` manifest reader. | IMPLEMENTED, TESTED |

## Build and test

```sh
cargo build
cargo test
```

The test suite is 51 tests in four groups:

| Group | Count | What it proves |
|---|---|---|
| `tds-lexer` unit tests | 19 | token kinds, spans, numeric/text/char literals, comments, maximal munch, error codes |
| `tds-lexer` conformance tests | 14 | the lexer matches `SYNTAX.md` §2, §4, §6.1, §8, §15 mechanically; every example and every conformance case lexes cleanly |
| `tds-cli` unit tests | 8 | manifest parsing, source discovery, command dispatch |
| `tds-cli` end-to-end tests | 10 | the real binary behaves as specified in `specification/TOOLCHAIN.md` |

## Using the CLI

```sh
tide check src/main.tds       # lexical check; exit 0 = clean, 1 = diagnostics
tide check                    # check every discovered .tds file
tide emit tokens src/main.tds # print the token stream
tide --help                   # the full surface
```

`tide check` is a **lexical** check only. A clean lexical check says nothing
about whether the program is valid TideScript — there is no parser yet.

## Scope boundary

This workspace implements the M1 deliverables only:

- the lexer;
- the frozen keyword registry (42 active + 5 reserved);
- `.tds` source discovery;
- the `tide.toml` manifest reader and the fixed CLI surface.

The parser (M2), semantic analysis and type checking (M3), bytecode and the VM
(M4), the developer ecosystem (M5), and the native backend (M6) are **not**
implemented. See `REPORTS/M1-COMPILER-FOUNDATION-REPORT.md`.
