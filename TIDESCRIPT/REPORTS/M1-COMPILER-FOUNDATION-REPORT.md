# TideScript — M1 Compiler Foundation: Completion Report

| | |
|---|---|
| **Milestone** | M1 — compiler foundation (Rust) |
| **Date** | 2026-12-13 |
| **Status** | **IMPLEMENTED and TESTED** for the M1 scope: the lexer, the frozen keyword registry, `.tds` discovery, the `tide.toml` manifest reader, and the fixed `tide` CLI surface. |
| **Gate** | M0.6 review **approved by the user on 2026-12-13** — M1 was blocked until then (brief §12) |

---

## 1. What was built

### 1.1 The Rust workspace

```text
compiler/
├── Cargo.toml                       # workspace, no external dependencies
├── README.md
├── crates/
│   ├── tds-lexer/                   # the lexer
│   │   ├── src/{lib,lexer,token,keyword,span,diagnostic}.rs
│   │   └── tests/lexer_conformance.rs
│   └── tds-cli/                     # the `tide` binary
│       ├── src/{main,commands,discover,manifest}.rs
│       └── tests/cli.rs
```

The workspace uses **`std` only** — no external crates (project rule 9). It
builds on stable Rust 1.70+; verified with 1.100.1 on an aarch64 host.

### 1.2 The lexer (`tds-lexer`)

Implements `specification/SYNTAX.md` §8 exactly:

| Rule | Implementation |
|---|---|
| §8.1 Identifiers | `[A-Za-z_][A-Za-z0-9_]*`, ASCII-only (D80); a non-ASCII character outside a literal is a lexical error |
| §2 Keyword registry | 42 active + 5 reserved keywords, frozen; reserved keywords lex as keywords so misuse is a *syntax* error in M2 |
| §8.4 Numeric literals | decimal, `0x`/`0b`/`0o`, floats, `_` separators that must sit between two digits, **no type suffixes** (D15) |
| §8.5 Text/char literals | double/single quotes, escapes `\n \t \r \0 \\ \" \' \u{…}` (1–6 hex digits), no multiline or raw strings (D80) |
| §4 Comments | `//` trivia, `///` doc comments retained as tokens for M5 tooling, nested `/* … */` |
| §6.1 / §15 Operators and punctuation | 15 multi-char + 12 single-char operators, 8 punctuation symbols, maximal munch |

Every token carries a `Span` with byte offsets and 1-based line/column, so
diagnostics, LSP ranges and documentation extraction can all use it later.

**Diagnostics.** A new `TDS-L` family (`TDS-L0001`…`TDS-L0009`), disjoint from
the M0 families (`TDS-T` types, `TDS-B` ownership, `TDS-S` security,
`TDS-R` runtime). Each code has one condition and a stable meaning.

### 1.3 The `tide` CLI (`tds-cli`)

The command surface is the one fixed by **D85**:

| Command | M1 behaviour |
|---|---|
| `tide check [paths…]` | lexes the given files (or every discovered `.tds` file), reports lexical diagnostics, prints the manifest entry unit and dependencies — **lexical check only** |
| `tide emit tokens FILE` | prints the token stream |
| `tide build/run/test/fmt/doc` | **not implemented** — exit code 2, with a message naming the milestone that owns them |
| `tide help`, `tide --version` | the surface and an honest status banner |

Exit codes: `0` success, `1` diagnostics/unknown command, `2` command exists but
is not implemented yet.

### 1.4 `.tds` discovery

Every `*.tds` file under the working directory, recursively, sorted
lexically; `.git`, `.svn`, `target`, `node_modules` and all dot-directories are
skipped. `.tdx` is never a source extension.

### 1.5 The `tide.toml` manifest reader

A TOML subset reader for `[package]` (`name`, `version`, `entry`),
`[dependencies]`, and `[sandbox]`, with inline tables, arrays, numbers,
booleans, and both string forms. Unknown tables and unknown keys are **errors**,
never silently ignored. Dependencies are **read and reported, not resolved** —
resolution belongs to `tpm` (M5).

The format and the CLI surface are specified in
[`specification/TOOLCHAIN.md`](../specification/TOOLCHAIN.md).

---

## 2. Bugs the tests found (and fixed)

The M1 test suite caught real defects in the first implementation — recorded
here because a milestone report that lists only successes hides the value of
the tests:

| # | Defect | How it was found | Fix |
|---|---|---|---|
| 1 | `:` (type annotation) was not in the operator table, so every annotated declaration was a lexical error | the conformance test "every example lexes without errors" | `:` moved into the punctuation table (it is punctuation per §15) |
| 2 | A line comment was emitted as an empty doc-comment token instead of being dropped as trivia | the `comments` unit test | line comments are now trivia; only `///` is retained |
| 3 | `_` separators were validated but **not preserved** in the token text (`1_000_000` became `1000000`) | the `numeric_literals` unit test | the separator is kept in the token text |
| 4 | The `\u{…}` decoder mis-parsed the escape body, so `'\u{00E9}'` failed to decode | the `text_and_char_literals` unit test | the decoder now reads the digits between the braces |
| 5 | A two-character literal produced a **cascade** of errors instead of one | the `text_and_char_literals` unit test | recovery consumes the rest of the literal and reports once |
| 6 | `0..9` (an unspaced range) was rejected as a malformed float, while `0 .. 9` worked | a direct CLI probe of a range expression | a `.` followed by another `.` ends the integer literal — `..`/`..=` are range operators |

Defect 6 is the most interesting: every example in the repository used the
spaced form, so only an explicit probe found it. The regression test
`ranges_are_not_mistaken_for_floats` now pins it.

---

## 3. Tests actually executed

Run on 2026-12-13 against Rust 1.100.1 (aarch64-unknown-linux-gnu):

```text
cd compiler && cargo test
  tds-lexer  unit tests                 19 passed; 0 failed
  tds-lexer  conformance tests          14 passed; 0 failed
  tds-cli    unit tests                  8 passed; 0 failed
  tds-cli    end-to-end tests           10 passed; 0 failed
  doc-tests                              0 tests
  ─────────────────────────────────────────────────────────
  total                                  51 passed; 0 failed
```

The four design-verification suites were re-run as well and still pass:

```text
python3 tests/grammar/check_grammar.py            15/15
python3 tests/conformance/syntax/run_conformance.py 43/43 (17 valid, 26 invalid)
python3 tests/spec/check_spec_consistency.py      all checks passed
python3 tests/spec/check_doc_examples.py          all examples behave as documented
```

### 3.1 What the tests prove — and what they do not

They prove that the **lexical layer** matches the specification and that the
CLI behaves as documented.

They do **not** prove that any TideScript program is valid, that any program
can be compiled, or that any program can be run. **No TideScript program has
ever been executed.** A lexically clean file may still be syntactically invalid
— there is no parser yet.

---

## 4. Specification documents touched

| File | Change |
|---|---|
| `specification/TOOLCHAIN.md` | **new** — the `tide` CLI surface, the `tide.toml` format, discovery rules, exit codes, and an explicit "what M1 does not provide" section |
| `specification/COMPILER_READINESS.md` | §1's token-category table corrected (it still said 34+8 keywords and "16 multi-char + 17 single-char" operators — stale since M0.4/M0.6) and marked as implemented for the lexer categories |
| `specification/LANGUAGE_SPEC.md` | §16/§17 updated: the Rust lexer and the CLI now exist; the "not implemented" list and the verification table say exactly what is and is not real |

No **language syntax** changed in M1. The grammar, the keyword registry and the
M0.2–M0.5 semantics are untouched.

---

## 5. What is explicitly NOT done

- **No parser and no AST in Rust.** The Python prototype in `tests/grammar/`
  is still the only thing that checks syntax; it is retired in M2, when its
  cases migrate into Rust tests.
- **No type checker, inference engine, borrow checker, capability checker or
  effect checker.** The M0.2–M0.4 rules are still unenforced.
- **No bytecode, no VM, no runtime, no native backend.** Nothing can be
  compiled or run.
- **No `tpm`,** no formatter, no documentation generator, no LSP server, no
  VS Code extension.
- **No TideScript program has ever been executed.**

---

## 6. Milestone status after M1

| Milestone | Status |
|---|---|
| M0.1–M0.5 | COMPLETE (design) |
| M0.6 | COMPLETE (design) — **approved by the user 2026-12-13** |
| **M1** | **COMPLETE (implemented + tested)** for its scope: lexer, keyword freeze, discovery, manifest reader, CLI surface |
| M2 — Parser & AST | **next** — a Rust parser implementing `GRAMMAR.ebnf` 1:1; the Python harness is retired and its corpus migrates to Rust tests |
| M3 — Semantic analysis & type checking | not started |
| M4 — Bytecode & VM | not started |
| M5 — Developer ecosystem | not started |
| M6 — Native backend | not started |

Open questions U19 (`opcode table` / `.tbc` layout), U20 (`rtlib` API) and
U21 (tail-call policy) remain open for M4/M6 and are unaffected by M1.
