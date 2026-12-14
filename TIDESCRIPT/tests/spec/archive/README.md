# ARCHIVED — the Python specification checkers (retired at M2)

**Status: ARCHIVED. Do not run these; do not extend them.**

| File | Retired because |
|---|---|
| `check_doc_examples.py` | it parsed documentation examples with the Python prototype, which no longer exists. The Rust replacement is `cargo test -p tds-parser --test doc_examples`. |

## The live checker

`tests/spec/check_spec_consistency.py` is **still live** — it is a
*design-verification* tool (not compiler code), and it checks the
specification set's internal consistency: decision IDs, open-question IDs,
diagnostic catalogs, relative links, and the keyword registry. It has no
dependency on the Rust parser, so it stayed.

At M2 it was extended to cover:

* the `TDS-L` (lexical) and `TDS-P` (parse) diagnostic families, whose
  catalogs now live in `specification/SYNTAX.md` §16;
* the frozen **Rust** keyword registry
  (`compiler/crates/tds-lexer/src/keyword.rs`) instead of the retired Python
  prototype's sets.

## The replacement for the doc-example check

```bash
cargo test -p tds-parser --test doc_examples
```

That test extracts every fenced ` ```tds ` block from every Markdown document
under `TIDESCRIPT/` and parses it with the real Rust parser, in the same
wrapping contexts (program / unit item / function body / expression) the
Python checker used. It asserts the same expectations: a block marked
`// EXPECT: PARSE FAILURE` must be rejected, a block marked `// CONCEPTUAL` is
skipped, and every other block must parse.
