# TideScript — Batch 2: Semantic Analysis, Name Resolution and Type Checker Foundation

| | |
|---|---|
| **Milestone context** | M3 (semantic analysis) — foundational subset only |
| **Sub-batches** | 2A–2F |
| **Status** | **IMPLEMENTED and TESTED** for the approved Batch 2 scope; full M3 is **DEFERRED** |
| **Date** | 2026-12-14 |
| **Evidence** | 32 `tds-sema` integration tests; 107/107 Rust workspace tests; specification consistency passes |

## What Batch 2 is

Batch 2 adds the first semantic phase to the compiler: `tds-sema` sits between `tds-parser` and the future code generator. It resolves names, builds scopes, and enforces the unambiguous foundational rules from the approved `TYPE_SYSTEM.md`. It does **not** execute TideScript and does not claim the whole type system, memory model, security model, or execution model is implemented.

A program that passes this phase is **syntactically valid and foundationally semantically valid**. It is not proven memory-safe, capability-safe, effect-safe, or executable.

## Sub-batch status

| Sub-batch | Scope | Status |
|---|---|---|
| 2A | `tds-sema` crate, diagnostic catalog, type/symbol/builtin representation, core analyzer, first 16 tests | **IMPLEMENTED, TESTED** |
| 2B | Declaration/type-resolution hardening: nominal record/enum symbols, generic type-argument arity, duplicate members/variants, local shadowing, alias cycles, D87/U22 | **IMPLEMENTED, TESTED** |
| 2C | Expression/operator hardening: mixed-width arithmetic, unary operators, casts, `?`, member/index rules, collection equality, ranges, payload-free enum ordering | **IMPLEMENTED, TESTED** |
| 2D | Functions, calls, `give` spans, inferred and explicit returns, labeled argument reordering, fall-off analysis, function literals | **IMPLEMENTED, TESTED** |
| 2E | `tide check` runs lex → parse → semantic analysis; CLI help/version/tests updated honestly | **IMPLEMENTED, TESTED** |
| 2F | Reports, documentation status updates, spec consistency, full verification | **IMPLEMENTED, TESTED** |

## Implemented behavior

### Names and scopes

- Unit items, imports, parameters, locals, record/enum members, and predeclared names enter a scope stack.
- Local shadowing is allowed; duplicate definitions in the same scope are `TDS-T0014`.
- Shadowing a predeclared name is `TDS-T0013`.
- The predeclared registry is frozen: primitive/container type names, `Option`, `Result`, `Dynamic`, `some`, `ok`, `err`, `request`, `verify`, `revoke`, `reveal`, `redact`, pointer helpers, and `core.console.print`/`println`.
- Unresolved **value** identifiers are `TDS-T0017` (D87), distinct from unknown **types** (`TDS-T0001`).

### Types and expressions

- Primitive types, nominal records/enums, tuples, functions, ranges, references and deferred generic/unknown types are represented.
- Literal adaptation is range-checked (`TDS-T0011`); no implicit numeric conversions or subtyping exist (D27/D28).
- Mixed-width arithmetic is `TDS-T0002`; operator type contracts follow `TYPE_SYSTEM.md` §5.5.
- Cast legality follows D27; `?` follows the Option/Result rule; collection equality is rejected in M0.2; range membership and payload-free enum ordering are supported.
- Generic instantiation, unspecified stdlib APIs, effects and capabilities degrade to `Type::Unknown` and **skip** dependent checks rather than emitting invented diagnostics.

### Declarations, functions and returns

- `var`/`const` declarations, annotations, unit-level constant ordering, assignment mutability (D32), record defaults, duplicate members and generic arity are checked.
- Calls check arity, labels and argument types; reordered labeled arguments bind to declaration order.
- `give` expressions use their real spans. Inferred returns require one common type; explicit returns check mismatch, missing `give`, and fall-off.
- `when` conditions must be `Bool`; diverging branches are analyzed for return totality.

## Diagnostic contract

The analyzer emits only the approved `TDS-T` family. It implements `TDS-T0001`…`TDS-T0016` and the single new code authorized by decision D87:

- `TDS-T0017` — unknown value identifier.

All 17 codes appear in exact-code assertions in `compiler/crates/tds-sema/tests/analyzer.rs`. Ownership (`TDS-B`), security (`TDS-S`), runtime (`TDS-R`) and code-generation diagnostics remain unimplemented design catalogs.

## Decisions and ambiguities

- **D87 — resolved and implemented.** Unknown value identifiers get their own stable code, `TDS-T0017`.
- **U22 — open.** Unit-level item order dependence was never fixed by M0. The implementation is deliberately whole-unit/order-independent for item lookup; unit-level `const` initializer ordering remains governed by `TYPE_SYSTEM.md` §5.10. This permissive choice is recorded as an implementation assumption, not an approved language decision.
- **Deferred constructs** are typed as `Unknown` rather than guessed: generic instantiation, cross-unit imports, capability/effect operations, and unspecified standard-library APIs.

## CLI integration

Before Batch 2E, `tide check` stopped after parsing. It now runs the full implemented front end:

```text
tide check FILE...
  lex      -> TDS-L diagnostics
  parse    -> TDS-P diagnostics
  analyze  -> TDS-T diagnostics
```

Exit code `0` means the file passed every implemented phase. Exit code `1` means diagnostics were reported. `emit tokens` and `emit ast` are unchanged. `build`, `run`, `test`, `fmt`, and `doc` still exit `2` and name their owning milestone.

`check` explicitly prints what it skips: ownership/borrows, capabilities/security, effects, generic instantiation, unspecified stdlib APIs, and all code generation.

## Verification

| Suite | Command | Result |
|---|---|---|
| Semantic analyzer | `cd compiler && cargo test --offline -p tds-sema` | **32/32 pass** |
| CLI end-to-end | `cd compiler && cargo test --offline -p tds-cli` | **24/24 pass** (8 unit + 16 end-to-end) |
| Full Rust workspace | `cd compiler && cargo test --offline` | **107/107 pass** |
| Specification consistency | `cd TIDESCRIPT && python3 tests/spec/check_spec_consistency.py` | all checks pass: D1–D87, U1–U22, 65 diagnostic codes, 42 active + 5 reserved keywords |

The batch found and fixed real defects during its own tests: duplicate diagnostics, false unknown-identifier errors for namespaces and capability tokens, generic type arguments being treated as placeholder type parameters, mixed-width operator reporting, incorrectly reordered labeled arguments, and fall-off detection based on the wrong statement.

## Known rough edges

- `tide check` with no paths scans every discovered `.tds` file, including intentionally invalid fixtures under `tests/`. Pass explicit paths for a clean project check.
- Whole-unit visibility for item lookup is an implementation choice while U22 remains open.
- Passing `tds-sema` is not a proof of memory safety, capability safety, effect correctness, or runnability.

## Honest status list

| Item | Status |
|---|---|
| `tds-sema` foundational analysis | **IMPLEMENTED, TESTED** |
| `TDS-T0001`…`TDS-T0017` catalog wiring | **IMPLEMENTED, TESTED** |
| D87 | **RESOLVED, IMPLEMENTED** |
| U22 | **OPEN** (implementation assumption recorded) |
| Full M3 type system | **DEFERRED** |
| Borrow/capability/effect checking | **DEFERRED** |
| Bytecode, VM, runtime, native backend | **NOT IMPLEMENTED** |
| TideScript program execution | **NONE** |
