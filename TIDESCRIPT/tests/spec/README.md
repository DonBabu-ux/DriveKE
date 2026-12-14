# TideScript — Specification Checkers

**Status: TESTED (document-level consistency only).** Run from `TIDESCRIPT/`:

```bash
python3 tests/spec/check_spec_consistency.py     # ids, catalogs, links, keywords
```

Latest actual result (2026-12-14): **consistency — all checks passed** (86 decisions, 21 open questions, 64 diagnostic codes across six families, 42 active + 5 reserved keywords, 23 documents scanned).

The documentation-example checker moved to Rust at M2:
`cargo test -p tds-parser --test doc_examples` (see
`compiler/crates/tds-parser/tests/doc_examples.rs`). The retired Python
version is kept in `archive/` for history.

## What it checks

| # | Check | Why it matters |
|---|---|---|
| 1 | Every `D<n>` mentioned in any document is defined exactly once in the master decision log (`specification/SYNTAX.md` §10), and the log is contiguous from D1 | a decision referenced but never recorded is an undocumented decision; a decision recorded twice is a contradiction waiting to happen |
| 2 | Every `U<n>` mentioned anywhere is defined in the open-questions table (`specification/SYNTAX.md` §11), contiguous from U1 | open questions must stay visible instead of being silently answered in prose |
| 3 | Every `TDS-<family><nnnn>` code mentioned anywhere is defined in its family catalog; no duplicates; each family contiguous from 0001 | diagnostic codes are a public contract for tooling; a gap or duplicate breaks consumers |
| 4 | Every relative Markdown link inside `TIDESCRIPT/` resolves to an existing file | broken cross-references between specification documents |
| 5 | The keyword registry in `specification/SYNTAX.md` §2 matches the frozen **Rust** registry (`compiler/crates/tds-lexer/src/keyword.rs`), and the declared "N active / M reserved" counts are correct | the normative registry and the implementation must not drift apart |

## What it does NOT prove

This is a **specification test**, not a compiler test. A passing run means the documents agree with each other — it does not mean any TideScript program is type-correct, memory-safe, secure, or runnable. No type checker, borrow checker, capability checker, VM, or runtime exists.

## The diagnostic families

| Family | Catalog | Area |
|---|---|---|
| `TDS-L` | `specification/SYNTAX.md` §16.1 | lexical |
| `TDS-P` | `specification/SYNTAX.md` §16.2 | syntactic |
| `TDS-T` | `specification/TYPE_SYSTEM.md` | types |
| `TDS-B` | `specification/MEMORY_MODEL.md` | ownership and borrows |
| `TDS-S` | `specification/SECURITY_MODEL.md` | security |
| `TDS-R` | `specification/EXECUTION_MODEL.md` | runtime |

## The documentation-example check (now in Rust)

`cargo test -p tds-parser --test doc_examples` extracts every fenced
` ```tds ` block from every document in `TIDESCRIPT/` and parses it with the
real Rust parser:

- a block that starts with `unit` is parsed as a program;
- otherwise it is tried as unit-level items, as a function body, and as an expression — a fragment is legitimate in any of those contexts;
- a block containing `// EXPECT: PARSE FAILURE` is asserted to **fail**;
- a block containing `// CONCEPTUAL` is **skipped** (it documents a prelude shape that user source cannot write) and counted separately.

It is how the M0.6 review found three documentation examples that the grammar
rejects. The Rust port keeps that behaviour and adds the real parser's
diagnostic codes.

## Negative control

The consistency checker is proven to fail when it should. Injecting a temporary document that references an undefined decision, an undefined open question, an undefined diagnostic code, and a missing link produced exactly four failures and exit code 1; removing the file restored a clean pass. Without this control, an "all checks passed" line would be meaningless.
