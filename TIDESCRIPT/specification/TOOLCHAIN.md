# TideScript — Toolchain Specification

| | |
|---|---|
| **Status** | MIXED — the parts marked **IMPLEMENTED** exist as tested Rust code; the rest is **APPROVED** design that no code implements yet |
| **Milestone** | M1 (compiler foundation) for the implemented parts; M5 for the rest |
| **Normative for** | the `tide` CLI surface and the `tide.toml` manifest format |
| **Implements** | decision D85 (`specification/SYNTAX.md` §10), `specification/EXECUTION_MODEL.md` §8 |

> **Honesty note.** A command or manifest key marked **not implemented** below does
> not exist in the compiler yet. `tide` refuses those commands with a message that
> names the milestone that owns them; it never pretends to succeed.

---

## 1. Project layout

A TideScript project is a directory containing a `tide.toml` manifest and one or
more `.tds` source files.

```text
my_project/
├── tide.toml          # project manifest (required by `tpm`; optional for `tide check`)
├── src/               # source directories — any layout is allowed
│   ├── main.tds
│   └── util/
│       └── helpers.tds
└── tests/             # test sources (M5)
```

**Source discovery.** `tide check` with no path argument collects every file
whose extension is `.tds` under the current directory, recursively, sorted
lexically for reproducibility. Hidden directories (any name starting with `.`)
and the directories `target`, `node_modules`, `.git`, `.svn` are skipped.

| Rule | Value | Status |
|---|---|---|
| Source extension | `.tds` | **IMPLEMENTED** (M1) |
| Discovery pattern | `**/*.tds` under the working directory | **IMPLEMENTED** (M1) |
| Skipped directories | `.git`, `.svn`, `target`, `node_modules`, and all dot-directories | **IMPLEMENTED** (M1) |
| Deterministic order | lexical sort of the collected paths | **IMPLEMENTED** (M1) |
| `.tdx` | **reserved — never a source extension** (Continuation 1) | **APPROVED** |
| Build output directory | `target/` | **PROPOSED** (M3/M4) |

**IMPLEMENTED** — discovery lives in `compiler/crates/tds-cli/src/discover.rs`
and is covered by unit and CLI tests.

> **Known rough edge (M1).** Discovery has no "exclude" concept yet, so
> `tide check` with no arguments inside *this* repository also scans the
> intentionally invalid fixtures under `tests/` and reports their lexical
> errors. That is the specified behaviour, not a bug: the manifest format
> gains an exclusion mechanism in M5 if the ecosystem needs one. To check a
> single file, pass it explicitly: `tide check examples/hello.tds`.

---

## 2. `tide.toml` — the project manifest

`tide.toml` is the TideScript project manifest (Continuation 1; D85). It is
read by `tide check` in M1; `tpm` will use the same file for dependency
resolution in M5.

### 2.1 Format

TOML. The reader implemented in M1 supports the subset TideScript needs:

- tables `[package]`, `[dependencies]`, `[sandbox]`;
- strings (`"…"` with `\"` `\\` `\n` `\t` `\r` escapes, or `'…'` literal strings);
- integers, floats, booleans;
- arrays `[a, b, c]`;
- inline tables `{ key = "value" }`;
- `#` comments (a `#` inside a string is not a comment).

Any table or key outside the supported set is an **error**, never silently
ignored.

### 2.2 Tables and keys

| Table | Key | Type | Meaning | Status |
|---|---|---|---|---|
| `[package]` | `name` | string | Project name; required, must not be empty | **IMPLEMENTED** (M1) |
| `[package]` | `version` | string | Project version | **IMPLEMENTED** (M1) |
| `[package]` | `entry` | string | Entry unit, e.g. `app.main`; defaults to `app.main` when absent | **IMPLEMENTED** (M1) |
| `[dependencies]` | *name* | string or inline table | A dependency on a `tpm` package: `"1.2.0"` for a registry version, `{ path = "../local" }` for a local path | **IMPLEMENTED** (M1 — read and reported; **not resolved**) |
| `[sandbox]` | *key* | string | Sandbox profile settings (e.g. `default = "deny"`) | **IMPLEMENTED** (M1 — read and reported; **not enforced**) |

### 2.3 Rules

1. A manifest **must** contain a `[package]` table with a non-empty `name`.
   A missing or empty package table is an error.
2. Unknown tables and unknown keys inside `[package]` are errors — a typo must
   not silently disable a setting.
3. Dependency **resolution** is not implemented: `tide check` prints the
   dependencies it found and does not fetch, build, or verify them. `tpm`
   owns resolution (M5).
4. The `[sandbox]` table is **read but not enforced** in M1. Sandbox
   enforcement belongs to the runtime (M4, `specification/EXECUTION_MODEL.md`
   §6.3) and to `tide run` (M4/M5).

### 2.4 Example

```toml
# tide.toml
[package]
name = "demo"
version = "0.1.0"
entry = "app.main"

[dependencies]
core = "0.2.0"
helpers = { path = "../helpers" }

[sandbox]
default = "deny"
```

**IMPLEMENTED** — the reader lives in `compiler/crates/tds-cli/src/manifest.rs`
and is covered by unit tests (valid manifest, inline table dependency, broken
manifests, `#` inside a string).

---

## 3. The `tide` CLI

The command surface is fixed by **D85**: `build`, `run`, `check`, `test`,
`fmt`, `doc`, `emit`. Dependency handling belongs to `tpm`, not `tide`.

| Command | Purpose | Current behaviour | Owning milestone |
|---|---|---|---|
| `tide build` | Compile the project to a `.tbc` artifact | **not implemented** — exits with code 2 and names M3/M4 | M3/M4 |
| `tide run` | Execute the project | **not implemented** — exits with code 2 and names M4 | M4 |
| `tide check` | Check the project without producing artifacts | **implemented front end** — lexes, parses and semantically analyses the given paths (or every discovered `.tds` file); reports `TDS-L`, `TDS-P` and `TDS-T` diagnostics, prints the manifest entry unit and dependencies, and states which checks are skipped | M1–Batch 2 (implemented); full typing DEFERRED |
| `tide test` | Run the test suite | **not implemented** — exits with code 2 and names M5 | M5 |
| `tide fmt` | Format sources | **not implemented** — exits with code 2 and names M5 | M5 |
| `tide doc` | Generate documentation from `///` comments | **not implemented** — exits with code 2 and names M5 | M5 |
| `tide emit tokens FILE` | Print the token stream of `FILE` | **implemented** — one token per line: kind, line, column, text | M1 |
| `tide emit ast FILE` | Print the parsed AST of `FILE` | **implemented** — an s-expression with one node per AST type | M2 |

### 3.1 Exit codes

| Code | Meaning |
|---|---|
| `0` | Success |
| `1` | Diagnostics were reported (lexical, syntax or semantic errors; unknown command; unreadable file) |
| `2` | The command exists but is **not implemented yet** |

### 3.2 Diagnostics

Lexical diagnostics use `TDS-L0001`…`TDS-L0009` (M1), syntax diagnostics use
`TDS-P0001`…`TDS-P0007` (M2), and foundational semantic diagnostics use
`TDS-T0001`…`TDS-T0017` (Batch 2, with `TDS-T0017` added by D87). These
families are disjoint from `TDS-B` (ownership/borrows), `TDS-S` (security) and
`TDS-R` (runtime), which remain unimplemented design catalogs.

The rendered form is:

```text
error[TDS-L0002]: unterminated text literal: a newline ends the literal
  --> src/main.tds:3:14
  |
3 |     var x := "unterminated;
  |              ^^^^^^^^^^^^^^
  = help: TideScript has no multiline text literals (D80)
```

### 3.3 The `tpm` package manager

`tpm` is the TideScript package manager (Continuation 1). It is **not
implemented** — no `tpm` binary exists. It owns dependency resolution against
`[dependencies]` in `tide.toml`. Planned for M5.

---

## 4. Compiler workspace layout (current)

```text
compiler/
├── Cargo.toml               # workspace root
├── crates/
│   ├── tds-lexer/           # the lexer (M1)
│   │   ├── src/
│   │   │   ├── lib.rs
│   │   │   ├── lexer.rs    # the scanner
│   │   │   ├── token.rs    # token kinds, operator/punctuation inventories
│   │   │   ├── keyword.rs  # the frozen keyword registry (42 active + 5 reserved)
│   │   │   ├── span.rs     # source locations
│   │   │   └── diagnostic.rs
│   │   └── tests/
│   │       └── lexer_conformance.rs   # binds the lexer to SYNTAX.md
│   ├── tds-ast/             # the AST (M2)
│   ├── tds-parser/          # the recursive-descent parser (M2)
│   ├── tds-sema/            # semantic analysis and foundational typing (Batch 2)
│   │   ├── src/
│   │   │   ├── lib.rs
│   │   │   ├── analyzer.rs
│   │   │   ├── diagnostic.rs
│   │   │   ├── types.rs
│   │   │   ├── symbols.rs
│   │   │   └── builtins.rs
│   │   └── tests/
│   │       └── analyzer.rs # exact-code semantic analyzer tests
│   └── tds-cli/             # the `tide` binary
│       ├── src/
│       │   ├── main.rs
│       │   ├── commands.rs
│       │   ├── discover.rs
│       │   └── manifest.rs
│       └── tests/
│           └── cli.rs      # end-to-end tests of the real binary
```

Build and test:

```sh
cd compiler
cargo build
cargo test
```

The workspace has **no external dependencies** (project rule 9) — `std` only.

---

## 5. What the current implementation does not provide

Stated explicitly so nothing here can be mistaken for a working compiler:

- no complete type checker — `tds-sema` enforces only the foundational subset;
- no borrow checker, capability checker or effect checker;
- no runtime, VM, bytecode container, or native backend;
- no `tpm` package manager;
- no formatter, documentation generator, LSP server, or debugger;
- **no TideScript program has ever been executed.**

See `REPORTS/M1-COMPILER-FOUNDATION-REPORT.md`,
`REPORTS/M2-PARSER-AST-REPORT.md` and
`REPORTS/BATCH2-SEMANTIC-ANALYSIS-REPORT.md` for milestone reports, and
`specification/LANGUAGE_SPEC.md` for the consolidated language specification.
