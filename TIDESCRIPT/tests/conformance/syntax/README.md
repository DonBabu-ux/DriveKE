# TideScript — Syntax Conformance Corpus (M0.1)

**Status: TESTED (grammar-parse level only).** Run:

```bash
python3 tests/conformance/syntax/run_conformance.py     # from TIDESCRIPT/
```

Latest actual result (2026-12-13): **43/43 pass** (17 valid, 26 invalid).

## What this corpus is

A file-per-rule conformance suite for the M0.1 grammar (`specification/GRAMMAR.ebnf`):

- `valid_<name>.tds` — must parse.
- `invalid_<name>.tds` — must be **rejected** with a syntax error; the header comment states the reason and the decision (D-number) it enforces.

The runner reports only what actually happened when executed; it never marks unexecuted tests as passing.

## What a PASS means (and does not mean)

PASS = the token stream was accepted/rejected exactly as the grammar requires. It does **not** mean a program is type-correct, memory-safe, or runnable — typing (M0.2), the memory model (M0.3), and the compiler (M1+) do not exist yet. The runner uses the parser prototype from `tests/grammar/check_grammar.py`; that prototype is not the TideScript compiler and will be retired when the Rust parser lands (M2), at which point these cases migrate into `tests/conformance/` as real Rust tests.

## Coverage map (Prompt 2 §8 categories)

| Required category | Cases |
|---|---|
| Valid programs | `valid_minimal_program`, `valid_declarations`, `valid_functions`, `valid_control_flow`, `valid_records_enums`, `valid_arrays_tuples`, `valid_generics`, `valid_security`, `valid_modules`, `valid_unsafe_block`, `valid_literals_comments`, `valid_when_expression` (D31, M0.2), `valid_option_result_constructors` (D29, M0.2) |
| Invalid declarations | `invalid_decl_no_initializer`, `invalid_decl_bare_colon_equals` |
| Invalid expressions | `invalid_expr_chained_comparison`, `invalid_expr_assignment_in_condition`, `invalid_array_unterminated` |
| Invalid function signatures | `invalid_func_param_missing_type`, `invalid_func_missing_end` |
| Invalid record definitions | `invalid_record_missing_colon`, `invalid_record_const_field` |
| Invalid generic syntax | `invalid_generic_angle_brackets` |
| Invalid control-flow structures | `invalid_control_dangling_otherwise`, `invalid_control_each_no_binding`, `invalid_when_expr_missing_otherwise` (D31) |
| Other invalid programs | `invalid_enum_positional_payload`, `invalid_stmt_missing_semicolon`, `invalid_security_missing_name`, `invalid_match_reserved` |

**M0.3 memory-model cases:** `valid_memory_allocation_borrows` (shared/managed prefixes, `&e`/`&mut e`), `valid_defer_arena_unsafe` (`defer`, `arena`, `unsafe fn`, unsafe block); `invalid_borrow_missing_operand`, `invalid_alloc_missing_target`, `invalid_defer_missing_end`, `invalid_unsafe_fn_missing_name`.

**M0.4 security-model cases:** `valid_effects_foreign` (effect declaration lists, `foreign fn … from "libc"`, capability calls, unsafe block around a foreign call); `invalid_effect_missing_name`, `invalid_foreign_missing_semicolon`, `invalid_foreign_in_record`.

**M0.6 review cases:** `valid_record_field_default` (a record field may carry a default initializer), `invalid_unit_var_missing_type` (D2: unit-level `var` requires an explicit type), `invalid_enum_variant_keyword_name` (keywords are not identifiers — `case none;` is rejected; the prelude's `none` is a keyword literal).

## Related suites

- `tests/grammar/` — the parser prototype and its own positive/negative regression set (15/15). The prototype is shared by this runner.
- `examples/` — illustrative programs, also grammar-checked by the harness.

Semantic conformance (types, ownership, capabilities) is future work: M0.2–M0.4 now specify those rules, but the suites can only exist after M1+ implements the checkers.
