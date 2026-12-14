# ARCHIVED — the Python grammar prototype (retired at M2)

**Status: ARCHIVED. Do not run this; do not extend it.**

## What this was

`check_grammar.py` was a hand-written tokenizer + recursive-descent parser in
Python, transcribed from `specification/GRAMMAR.ebnf`. It was written during
M0.1 as a **specification-verification tool**: it checked that every file in
`examples/` parsed under the grammar and that every file in `tests/grammar/negative/`
was rejected.

It was never the TideScript compiler. It did not type-check, interpret, or
execute anything.

## Why it was retired

The M2 acceptance criterion (`specification/COMPILER_READINESS.md` §7.3) says:

> The Python prototype is retired/archived with a note pointing at its
> replacement.

The Rust parser (M2) is the real thing: it implements the EBNF 1:1, carries
spans on every AST node, reports every syntax error in a file (not just the
first), and emits the stable `TDS-P` diagnostic family. The prototype could do
none of that.

## The replacement

| What the prototype did | What does it now |
|---|---|
| `python3 tests/grammar/check_grammar.py` | `cargo test -p tds-lexer -p tds-parser` — the Rust lexer/parser test suites |
| `python3 tests/conformance/syntax/run_conformance.py` (archived alongside) | `cargo test -p tds-parser --test conformance` — the same corpus, in Rust, with an expected diagnostic code per invalid case |
| the negative corpus in `tests/grammar/negative/` | `cargo test -p tds-parser --test negative` — the same seven files, in Rust |
| the documentation-example check | `cargo test -p tds-parser --test doc_examples` |
| the keyword cross-check | `cargo test -p tds-lexer --test lexer_conformance` and `python3 tests/spec/check_spec_consistency.py` |

## Why the files are kept

They are kept **as history**, not as infrastructure. The prototype found real
defects during M0.1–M0.6 (the `:=` misuse in the examples, the `each` binding,
the array literal, the index fix), and its reasoning is recorded in the M0
completion reports. Keeping the source makes that reasoning auditable.

Nothing imports this directory. Nothing runs it. If it is ever needed again for
archaeology, read it — do not execute it.

## The retired prototype's own warning

The prototype's header already said the truth, and the header is left intact
below for the record:

> * Not the TideScript compiler. The compiler is Rust and starts at M1,
>   gated on the M0.6 specification review.
> * Not a type checker, interpreter, or executor. No program is run,
>   no output is produced, no semantics are tested.
> * Not a deliverable of the language. It will be archived or deleted
>   once the Rust lexer/parser (M1/M2) supersedes it.
