# ARCHIVED — the Python syntax conformance runner (retired at M2)

**Status: ARCHIVED. Do not run this; do not extend it.**

## What this was

`run_conformance.py` executed the syntax conformance corpus in
`tests/conformance/syntax/` against the Python prototype parser in
`tests/grammar/`. A `valid_*.tds` file had to parse; an `invalid_*.tds` file
had to be rejected.

## Why it was retired

The M2 acceptance criterion (`specification/COMPILER_READINESS.md` §7.2)
requires that every conformance case passes **as a Rust test**, and that an
invalid case is "diagnosed with the expected code" — not merely rejected.
The Python runner could only say "rejected"; it had no diagnostic codes.

## The replacement

```bash
cargo test -p tds-parser --test conformance
```

That test runs the *same corpus files* against the real Rust parser and
asserts a specific `TDS-P` code for every invalid case. The expected codes
live in one reviewable table at the top of
`compiler/crates/tds-parser/tests/conformance.rs`.

The corpus itself was **not** deleted — only the runner was. The files are the
test data; the Rust test is the harness.

## Honesty note

A PASS in either runner means *grammar-parse behaviour only*: the file was
accepted or rejected as the grammar requires. It does **not** mean the program
is type-correct, memory-safe, or runnable. No TideScript program has ever
been executed.
