# TideScript — Syntax Conformance Corpus (M0.1)

**Status: TESTED (grammar-parse level only).** Run:

```bash
cd TIDESCRIPT/compiler
cargo test -p tds-parser --test conformance
```

Latest actual result (2026-12-14): **45/45 pass** (17 valid, 28 invalid),
against the Rust parser.

## What this corpus is

A file-per-rule conformance suite for the grammar (`specification/GRAMMAR.ebnf`):

- `valid_<name>.tds` — must parse, with **no** diagnostic.
- `invalid_<name>.tds` — must be **rejected** with a *specific* diagnostic
  code; the header comment states the reason and the decision (D-number) it
  enforces.

The Rust test asserts the expected code for every invalid case. The table
lives at the top of `compiler/crates/tds-parser/tests/conformance.rs`, so it
is reviewable in one place.

The corpus reports only what actually happened when executed; it never marks
unexecuted tests as passing.

## What a PASS means (and does not mean)

PASS = the token stream was accepted/rejected exactly as the grammar requires,
with the expected diagnostic code where one is expected. It does **not** mean
a program is type-correct, memory-safe, or runnable — typing (M0.2), the
memory model (M0.3), and code generation (M3+) are not implemented. No
TideScript program has ever been executed.

## Coverage map (Prompt 2 §8 categories)

| Required category | Cases |
|---|---|
| Valid programs | `valid_minimal_program`, `valid_declarations`, `valid_functions`, `valid_control_flow`, `valid_records_enums`, `valid_arrays_tuples`, `valid_generics`, `valid_security`, `valid_modules`, `valid_unsafe_block`, `valid_literals_comments`, `valid_when_expression` (D31, M0.2), `valid_option_result_constructors` (D29, M0.2) |
| Invalid declarations | `invalid_decl_no_initializer`, `invalid_decl_bare_colon_equals` |
| Invalid expressions | `invalid_expr_chained_comparison`, `invalid_expr_assignment_in_condition`, `invalid_array_unterminated`, `invalid_assign_to_literal` |
| Invalid function signatures | `invalid_func_param_missing_type`, `invalid_func_missing_end` |
| Invalid record definitions | `invalid_record_missing_colon`, `invalid_record_const_field` |
| Invalid generic syntax | `invalid_generic_angle_brackets` |
| Invalid control-flow structures | `invalid_control_dangling_otherwise`, `invalid_control_each_no_binding`, `invalid_when_expr_missing_otherwise` (D31) |
| Other invalid programs | `invalid_enum_positional_payload`, `invalid_stmt_missing_semicolon`, `invalid_security_missing_name`, `invalid_security_param_not_literal` (D78), `invalid_match_reserved` |

**M0.3 memory-model cases:** `valid_memory_allocation_borrows` (shared/managed prefixes, `&e`/`&mut e`), `valid_defer_arena_unsafe` (`defer`, `arena`, `unsafe fn`, unsafe block); `invalid_borrow_missing_operand`, `invalid_alloc_missing_target`, `invalid_defer_missing_end`, `invalid_unsafe_fn_missing_name`.

**M0.4 security-model cases:** `valid_effects_foreign` (effect declaration lists, `foreign fn … from "libc"`, capability calls, unsafe block around a foreign call); `invalid_effect_missing_name`, `invalid_foreign_missing_semicolon`, `invalid_foreign_in_record`.

**M0.6 review cases:** `valid_record_field_default` (a record field may carry a default initializer), `invalid_unit_var_missing_type` (D2: unit-level `var` requires an explicit type), `invalid_enum_variant_keyword_name` (keywords are not identifiers — `case none;` is rejected; the prelude's `none` is a keyword literal).

**M2 cases:** `invalid_assign_to_literal` (D1: the left side of an assignment must be an lvalue), `invalid_security_param_not_literal` (D78: capability constraint values are literals only).

## Related suites

- `tests/grammar/negative/` — seven programs the grammar must reject, run by `cargo test -p tds-parser --test negative`.
- `tests/spec/archive/check_doc_examples.py` — the retired documentation-example check; the Rust replacement is `cargo test -p tds-parser --test doc_examples`.
- `examples/` — illustrative programs, parsed by `cargo test -p tds-parser --test conformance`.

Semantic conformance (types, ownership, capabilities) is future work: M0.2–M0.4
specify those rules, but the suites can only exist after the checkers are
implemented.
