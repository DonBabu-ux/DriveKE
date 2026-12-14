# TideScript — Grammar Test Corpus (M0.1 → M2)

**Status: the corpus is live; the Python harness is archived.**

## What is here

| Path | What it is | Status |
|---|---|---|
| `negative/` | Seven programs that the grammar must **reject**. | LIVE — executed by `cargo test -p tds-parser --test negative` |
| `archive/check_grammar.py` | The retired Python tokenizer + parser. | ARCHIVED — never run |
| `archive/README.md` | Why it was retired and what replaced it. | — |

## The negative suite

Each file isolates one mistake. The Rust test asserts a **specific**
diagnostic code for each — not merely "some error".

| File | Guards against | Expected code |
|---|---|---|
| `missing_end.tds` | unterminated `do … end` block | `TDS-P0002` |
| `chained_comparison.tds` | non-associative comparison (D4) | `TDS-P0005` |
| `reserved_keyword.tds` | reserved keywords used as identifiers | `TDS-P0003` |
| `bad_float.tds` | malformed float (`1.`) | `TDS-L0005` |
| `double_end_chain.tds` | resuming a `when` chain after its terminating `end` (D3) | `TDS-P0001` |
| `assignment_in_condition.tds` | assignment used as an expression (D1) | `TDS-P0001` |
| `multiline_text.tds` | raw newline inside a text literal (U9) | `TDS-L0002` |

Two of the seven are **lexical** errors (the lexer catches them first); the
other five are **syntactic**. The Rust test records which family each case
belongs to.

## How to run it

```bash
cd TIDESCRIPT/compiler
cargo test -p tds-parser --test negative
```

## What this does NOT test

- **Not type checking.** A rejected file may be rejected for a syntax reason
  only; nothing here says whether a program is type-correct.
- **Not semantics.** No program is executed. No TideScript program has ever
  been run.
- **Not the compiler.** The Rust parser is the compiler's front end; it is
  not a compiler in the sense of "produces an executable".

## History

The corpus was created during M0.1, when the Python prototype was the only
parser. The harness caught one real defect during development — examples used
`:=` for reassignment, violating decision D1 — which was fixed in the examples
*and* in `SYNTAX.md` §7.1 before any further work built on them.
