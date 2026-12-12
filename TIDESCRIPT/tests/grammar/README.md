# TideScript — Grammar Validation Harness (M0.1)

**Status: TESTED (grammar-parse level only). Nothing else is tested.**

## What this is

`check_grammar.py` is a throwaway development tool that checks the M0.1 syntax specification against itself:

- every file in `examples/` **must parse** under `specification/GRAMMAR.ebnf`, and
- every file in `negative/` **must be rejected** with a syntax error.

It is a hand-written tokenizer + recursive-descent parser transcribed from `GRAMMAR.ebnf`. Where the script and the EBNF disagree, the EBNF is normative and the script gets fixed.

## What this is NOT

- **Not the TideScript compiler.** The compiler is Rust and starts at M1, gated on the M0.6 specification review.
- **Not a type checker, interpreter, or executor.** No program is run, no output is produced, no semantics are tested. A PASS on an example means only: the token stream is grammatical.
- **Not permanent test infrastructure.** It will be archived or deleted once the Rust lexer/parser (M1/M2) supersedes it. The *cases* here become seeds for the real conformance suite in `tests/conformance/`.

## Usage

```bash
cd TIDESCRIPT
python3 tests/grammar/check_grammar.py
```

Exit code 0 = all checks pass; 1 = any check fails.

## Negative suite coverage

| File | Guards against |
|---|---|
| `missing_end.tds` | unterminated `do … end` block |
| `chained_comparison.tds` | non-associative comparison (D4) |
| `reserved_keyword.tds` | reserved keywords used as identifiers |
| `bad_float.tds` | malformed float (`1.`) |
| `double_end_chain.tds` | resuming a `when` chain after its terminating `end` (D3) |
| `assignment_in_condition.tds` | assignment used as an expression (D1) |
| `multiline_text.tds` | raw newline inside a text literal (U9) |

## Current result (2026-12-12)

13/13 checks pass (6 positive examples, 7 negative examples). The harness caught one real defect during development — examples used `:=` for reassignment, violating decision D1 — which was fixed in the examples *and* in `SYNTAX.md` §7.1 before any further work built on them.
