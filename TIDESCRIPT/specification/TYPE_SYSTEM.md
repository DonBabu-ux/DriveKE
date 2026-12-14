# TIDESCRIPT — Type System Specification (M0.2)

| | |
|---|---|
| **Status** | APPROVED (design). Foundational subset **IMPLEMENTED and TESTED** in Batch 2 (`tds-sema`); the full checker remains a contract for later M3 work |
| **Milestone** | M0.2 — Type system |
| **Depends on** | [`SYNTAX.md`](SYNTAX.md) (M0.1), [`GRAMMAR.ebnf`](GRAMMAR.ebnf) |
| **Version** | 0.2.0-m0.2 (2026-12-13) |
| **Resolves** | U1 (when-expressions), U2 (default literal types), U3 (Option/Result constructors), U4 (omitted return types), U7 (shadowing), U10 (implicit conversions) |

This document defines the static type system of TideScript: the type universe, inference, checking rules, conversions, and Option/Result semantics. Syntax is owned by `SYNTAX.md`; where this document and the grammar disagree, the grammar wins for *shape* and this document for *meaning*. Every new decision carries an M0.2 decision number (D25+), continuing the M0.1 log.

**Standing honesty note:** a foundational semantic checker exists (`tds-sema`, Batch 2) and enforces the rules explicitly marked implemented in `REPORTS/BATCH2-SEMANTIC-ANALYSIS-REPORT.md`. The rest of this document remains a binding M3 contract; no unimplemented rule is claimed as enforced.

---

## 1. Principles

1. **Static and total:** every binding, field, parameter, and return is either annotated or inferable; a program that does not type-check does not run.
2. **No surprises:** no implicit numeric conversions (D27), no subtyping (D28), no null (D13 — `none` only), checked arithmetic (D26). If a value changes representation, the program says so with `as`.
3. **Nominal where identity matters, structural where it doesn't:** records and enums are nominal; tuples and function types are structural.
4. **Local inference, explicit surfaces:** function bodies infer; unit-level items and API surfaces are annotated (D2).

## 2. The type universe

### 2.1 Primitive types (predeclared, may not be shadowed — D30)

| Type | Width | Value range / notes |
|---|---|---|
| `Int8` | 8-bit signed | −128 … 127 |
| `Int16` | 16-bit signed | −32 768 … 32 767 |
| `Int32` | 32-bit signed | −2 147 483 648 … 2 147 483 647 |
| `Int64` | 64-bit signed | −2⁶³ … 2⁶³−1 — **default integer type (D25)** |
| `UInt8` | 8-bit unsigned | 0 … 255 |
| `UInt16` | 16-bit unsigned | 0 … 65 535 |
| `UInt32` | 32-bit unsigned | 0 … 4 294 967 295 |
| `UInt64` | 64-bit unsigned | 0 … 2⁶⁴−1 |
| `Float32` | IEEE-754 binary32 | incl. NaN, ±Inf |
| `Float64` | IEEE-754 binary64 | incl. NaN, ±Inf — **default float type (D25)** |
| `Bool` | — | `true`, `false` |
| `Char` | — | exactly one Unicode scalar value (U+0000…U+10FFFF, surrogates excluded) |
| `Text` | — | a sequence of `Char`; in-memory UTF-8 (layout: M0.5) |
| `Void` | — | the unit type; its only value is the literal `()` |
| `Dynamic` | — | any value, checked at runtime (§2.7) |

### 2.2 Compound types

| Form | Kind | Identity | Notes |
|---|---|---|---|
| `record R …` | product | **nominal** (unit + name + type args) | fields per D20; construction by labeled call |
| `enum E …` | sum | **nominal** | variants `E.V`, named payloads (D7) |
| `(A, B, …)` | tuple | **structural** | fixed arity; 1-tuple `(T,)`; `()` is the `Void` value, not a type |
| `fn(A, B) -> R` | function | **structural** | parameter *names* are not part of the type |
| `Array[T]` | container | nominal (predeclared generic) | fixed or growable — semantics finalized with the memory model (M0.3) |
| `List[T]`, `Set[T]`, `Map[K, V]` | containers | nominal | literal syntax deferred (U13) |
| `Option[T]`, `Result[T, E]` | predeclared generic enums (§7) | nominal | `none` keyword; `some`/`ok`/`err` constructors (D29) |
| `alias` (`type X = Y`) | transparent | = target | aliases are interchangeable with their target everywhere; opaque/newtype is U11 (open) |

**No subtyping exists in M0.2 (D28).** Two distinct record types with identical fields are unrelated. A `List[Int64]` is not a `List[Int32]`. Type parameters instantiate exactly.

### 2.3 Type compatibility (assignment / argument passing)

A value of type `S` is compatible with an expected type `T` iff:

1. `S` and `T` are **identical** (nominal identity, or structural equality for tuples/function types, or the same alias target), **or**
2. `S` is an **integer or float literal** whose default type (§3) differs from `T`, and `T` is a numeric type the literal's *value* fits (literal adaptation, §3), **or**
3. `S` is `none` and `T` is `Option[X]` for some `X` (polymorphic `none`).

Nothing else — in particular there is no int→float adaptation, no numeric coercion, no `Void`/`()` confusion (`()` is the value; `Void` is the type).

### 2.4 `Dynamic` (restricted)

- `e as Dynamic` is always legal; it boxes the value (representation: M0.5).
- A `Dynamic` value supports **no operators and no member access**; the only way out is `d as T`, a **runtime-checked** conversion that traps if the stored value is not of type `T` (trap semantics §6.3).
- `Dynamic` exists for interop and scripting edges; it is deliberately hostile to everyday code. Whether the security model restricts `Dynamic` is an M0.4 item.

## 3. Literal typing (resolves U2 — D25)

| Literal | Default type | Context adaptation |
|---|---|---|
| integer (dec/hex/bin/oct) | `Int64` | adapts to any integer type given by context **iff the value fits** that type; otherwise compile error `TDS-T0011` |
| float | `Float64` | adapts to `Float32` (rounding at compile time is *not* performed — the literal must be representable; overflow to infinity is an error) |
| `"…"` | `Text` | none |
| `'…'` | `Char` | none |
| `true`/`false` | `Bool` | none |
| `none` | polymorphic → `Option[T]` | `T` from expected type; otherwise `TDS-T0003` |
| `()` | `Void` | none |

"Context" means: a type annotation, a parameter type at a call site, an expected branch type of a `when` expression, a `give` type, or a comparison against a typed value. **Integer literals never adapt to float types** — write `1.0`. A literal that adapts is not a conversion; the program text denotes the same mathematical value.

## 4. Inference

- **Locals:** `var x := e;` / `const x := e;` infer `x`'s type as the type of `e` after literal adaptation. If `e`'s type still contains an unresolved parameter (e.g., bare `none`, bare `err(e)`), it is a compile error `TDS-T0003` — add an annotation.
- **Omitted return types (resolves U4):** `fn f(…) do … end` without `-> T` infers its return type from the `give` expressions: all `give` expressions must have one common type (literal-adapted); if the body can complete without `give`, the inferred type is `Void` and any `give e;` with `e` non-`Void` is an error. An *explicit* `-> T` with a body that can fall off the end requires `T = Void` (`TDS-T0012`).
- **Generic instantiation:** at a call of `f[T1, …]`, explicit `[…]` pins the parameters; otherwise parameters unify against argument types. A parameter that never appears in a parameter type cannot be inferred and must be given explicitly (`TDS-T0003`). There are **no bounds in M0.2** (§8): a `T` value may be bound, passed, returned, stored, and wrapped in `Option`/containers — any *operation* on `T` (operators, methods, field access) is a compile error until bounds exist with `trait` (future milestone).
- **`when` expressions:** condition must be `Bool`; all branch expressions unify to one type (literal adaptation allowed per branch); otherwise `TDS-T0015`.
- **`each`/`for` bindings:** `each v in xs` — `v`'s type is the element type of `xs` (`Array[T]`/`List[T]`/`Set[T]`/`Text`→`Char`/`Map[K,V]`→`(K, V)`); `for i in r` — `i`'s type is `r`'s operand type (§5.9). Iteration order: `Array`/`List`/`Text` = positional; `Map`/`Set` = **insertion order** (D63 — resolved in M0.5; this supersedes the earlier "unspecified" wording).

## 5. Checking rules per construct

### 5.1 Bindings and assignment (D1, D32)

- Declaration: initializer type compatible with annotation (or inference). Re-declaration in the same scope is an error `TDS-T0014`.
- Assignment `place = e;` requires **both keys of mutability (D32)**:
  1. the **root binding** is `var`, and
  2. every **record field traversed** by the place path was declared with the `var` prefix (bare fields are frozen forever).
  Tuples are immutable everywhere: `t.0 = v` is always `TDS-T0004` (the grammar admits the shape; the checker rejects it). Index assignment `a[i] = v` needs root-`var` only (containers are mutable through a `var` root).
- Violations (const root, bare field, tuple element) are compile errors (`TDS-T0004`), never silent.
- Compound assignment `place op= e;` behaves as `place = place op e` under the same rules.

### 5.2 Calls and construction

- Positional and labeled arguments may not be mixed in one call; labels must match declared parameter names exactly (`TDS-T0005`); arity must match (`TDS-T0007`).
- Calls **through function-typed values are positional only** — labels belong to declared functions.
- Record construction requires exactly the record's required fields (fields with defaults may be omitted); unknown labels are errors; field order is free.
- Enum variant construction `E.V(label: e, …)` requires exactly the variant's payload fields.
- Constructors `some(e)`, `ok(e)`, `err(e)` and the `none` literal follow §7.

### 5.3 Member access

- `v.f` on a record: `f` must be a declared field (bare or `var`) or method; the result type is the field's type (methods: the declared return type).
- `v.m(…)` on a record method: the receiver binds implicitly; inside the method, the record's fields are in scope and follow the same mutability rules as any place (M0.3 will refine aliasing).
- `.0 … .n` on a tuple: `n` must be **less than the tuple's arity** (static error otherwise); result type is the corresponding component.
- Accessing a non-`open` item from another unit: `TDS-T0016` (visibility rule from M0.1 §3, enforced from M3).

### 5.4 Indexing

- `xs[i]` — `xs: Array[T]` or `List[T]`, `i`: any integer type (value checked at runtime; out-of-bounds traps, §6.3); result `T`.
- Comma-separated index arguments `xs[i, j]` are grammatical; in M0.2 they are **only** meaningful as explicit generic type application `f[T, U](…)` on a callable; multi-dimensional container indexing does not exist yet and using `[,]` on a container is `TDS-T0008`.
- `T` is not indexable in M0.2 (no bounds); `Text` indexing is deliberately **deferred** (§5.6 note).

### 5.5 Operators (operand-type contracts)

Arithmetic `+ - * / %`:

| Left | Right | Result | Notes |
|---|---|---|---|
| integer type I | same I | I | `/` truncates toward zero; `%` takes the dividend's sign; `/`/`%` by zero **traps**; overflow **traps** (D26) |
| `Float32/64` F | same F | F | IEEE-754 semantics incl. NaN propagation; `/` by zero yields ±Inf/NaN (not a trap) |
| `Text` | `Text` | `Text` | `+` is concatenation (only non-numeric `+`) |

No mixed-width arithmetic: `Int32 + Int64` is `TDS-T0002` — convert explicitly with `as` (§6). No arithmetic on `Bool`, `Char`, `Text` (beyond `+`), or `Dynamic`.

Bitwise `& | ^ << >>`: integer types only, operands of the **same type**; shift amount must be `<` the bit width at runtime, else **trap**; shift result type is the left operand's type.

Equality `== !=`: primitives (integers, floats — IEEE, `NaN != NaN` —, `Bool`, `Char`, `Text`), tuples pairwise, records field-wise (same nominal type), enums of the same type, `Option`/`Result` component-wise, `Void`. **Collection equality is not defined in M0.2** — use stdlib comparison when it exists (deferred); comparing two collections is `TDS-T0008`. `Dynamic` comparison is allowed and performed at runtime.

Ordering `< <= > >=`: integers, floats, `Char` (code-point order), `Text` (code-point lexicographic), and **payload-free enums** (declaration order). Not defined for `Bool`, records, tuples, payload-carrying enums.

Logical `and or not`: `Bool` only; `and`/`or` short-circuit (right operand evaluated only if needed — evaluation model finalized M0.5).

Unary `-`: signed integers and floats (applying it to an unsigned type is `TDS-T0008`). Unary `not`: `Bool`.

`in`: `x in xs` for `xs: Array[T]/List[T]/Set[T]` with `x: T` (equality per above); `k in m` for `m: Map[K,V]` (key membership); `sub in t` for `t: Text` with `sub: Text` or `sub: Char`; `i in r` for a range `r` (§5.9). Result `Bool`.

### 5.6 `Text` and `Char`

`Text` is a value sequence of `Char`. M0.2 defines: concatenation, comparison, equality, `in`, literals with escapes (`SYNTAX.md` §8.5). **Text indexing and slicing are deferred** (they force byte-vs-scalar decisions and performance guarantees that belong with the M0.5 layout); they will arrive with stdlib methods, not operator syntax.

### 5.7 Ranges

`a .. b` (exclusive) / `a ..= b` (inclusive): operands must be the **same integer type**; `a` may exceed `b` (the range is then empty). Ranges are values; they are consumed by `for`, `each`? no — by `for` and `in` in M0.2; storing ranges in variables is allowed but they expose no operators.

### 5.8 `when` expressions (resolves U1 — D31)

`when c do e1 otherwise do e2 end` — every branch (statement *and* expression form) is `do`-prefixed; `c: Bool`; branches unify; `otherwise` is mandatory (totality). Chained `otherwise when … do …` follows D3's single-`end` rule. A when-expression **cannot** be used as a standalone statement (statement position parses as `when_statement`, whose branches are statement lists — this is the disambiguation documented in `GRAMMAR.ebnf`).

### 5.9 Control flow

- `when` statement: condition `Bool`; branches are scopes.
- `while c do … end`: `c: Bool`.
- `loop do … end`: infinite; exits only via `stop` (or `give`).
- `for i in r`: `r` a range; `i`'s type = operand type.
- `each v in xs`: per §4 element typing.
- `give;` legal only in `Void` functions; `give e;` checked against the return type.

### 5.10 Constant expressions (unit-level `const`)

A `const` initializer must be a **constant expression**: literals; operators applied to constant expressions; references to previously declared unit-level `const`s; labeled record/enum/`some`/`ok`/`err` construction whose payloads are constant expressions; `none`; parenthesized forms. Calls to ordinary functions are **not** constant expressions. `var` initializers are unrestricted. Enforcement begins at M3.

## 6. Conversions (resolves U10 — D27)

### 6.1 Implicit conversions

**None.** Between distinct numeric types, between records, between enums, between anything — there is no implicit conversion in TideScript M0.2. The only implicit acts are literal adaptation (§3) and polymorphic `none` — both are *typing* of program text, not runtime conversion.

### 6.2 The `as` operator (checked conversion table)

| From → To | Semantics |
|---|---|
| integer → integer | **checked**: traps at runtime if the value does not fit the target type |
| integer → float | always allowed; may lose precision for Int64→Float32 |
| float → integer | truncates toward zero; **traps** if the result is out of the target's range or the operand is NaN/±Inf |
| float → float | allowed; may lose precision |
| `Char` → `UInt32` | allowed (scalar value) |
| `UInt32` → `Char` | **checked**: traps unless the value is a Unicode scalar value |
| any → `Dynamic` | allowed (boxes) |
| `Dynamic` → T | **runtime-checked**: traps on type mismatch |
| anything else | compile error `TDS-T0002` (e.g., `Bool as Int32`, record → record) |

### 6.3 Traps

A **trap** is a deterministic runtime error with a defined diagnostic (overflow, out-of-range conversion, out-of-bounds index, divide/modulo by zero, bad shift width, failed `Dynamic` cast, failed `UInt32 → Char`). Traps are never undefined behavior. **Resolved in M0.5:** traps are **not catchable in user code** — they unwind deterministically (running pending destructors and `defer` cleanups), report a stable runtime code (`TDS-R0001…R0012`, see [`EXECUTION_MODEL.md`](EXECUTION_MODEL.md) §9.1), and terminate the program; the stdlib may offer checked variants that return `Result` instead of trapping. Native-backend parity is mandatory (brief §7) and is defined as a testable contract in `EXECUTION_MODEL.md` §7.4.

## 7. Option and Result (resolves U3 — D29)

Normative definitions (predeclared, may not be re-defined). **These are the shapes of the prelude-declared types, not user-writable source** — user code cannot declare them, and the `none` variant cannot be written with `case none;` because `none` is a keyword literal, not an identifier (M0.6 review finding; enforced by `invalid_enum_variant_keyword_name.tds`):

```tds
// CONCEPTUAL — prelude-declared type shape; not writable in TideScript source.
enum Option[T] do
    case some(value: T);
    case none;
end

enum Result[T, E] do
    case ok(value: T);
    case err(error: E);
end
```

Consequently the absent value is spelled with the `none` **keyword literal**; the qualified spelling `Option.none` is **not** valid syntax (the qualified forms of the other constructors remain valid — see §7.1).

### 7.1 Constructors

| Form | Type | Notes |
|---|---|---|
| `none` | `Option[T]` | keyword literal; `T` inferred from context (`TDS-T0003` if impossible) |
| `some(e)` | `Option[T]`, `T` = type of `e` | predeclared constructor |
| `ok(e)` | `Result[T, E]`, `T` = type of `e`, `E` from context | `E` must be inferable from the expected type, else `TDS-T0003` |
| `err(e)` | `Result[T, E]`, `E` = type of `e`, `T` from context | same rule for `T` |

`some`/`ok`/`err` are **predeclared constructor names**: they cannot be shadowed or redefined (D30). The qualified forms `Option.some(e)`, `Result.ok(e)`, `Result.err(e)` remain valid (they are the underlying variants).

### 7.2 The `?` propagation operator

`e?` where `e : Option[T]` or `Result[T, E]`:

- In a function returning `Option[U]`: `none` → the function immediately returns `none`; `some(v)` → the expression's value is `v : T`.
- In a function returning `Result[U, E2]`: `err(x)` → the function immediately returns `err(x)` — requires `E` **identical to** `E2` (cross-error-type conversion is future work); `ok(v)` → `v : T`.
- Anywhere else — a function not returning `Option`/`Result`, or an operand that is neither — is `TDS-T0010`.
- `?` may chain with postfix operations: `find(id)?.name` is `Option`-flattened per the rules above (each `?` applies to its own operand).

### 7.3 Consuming Option/Result without `match`

M0.2 has no pattern matching (`match` stays reserved, U12 open). The intended ergonomic path is `?` for propagation plus future stdlib helpers (`is_none`, `unwrap_or`, …) — none exist yet, and none may be claimed. This is an honest gap of the current design stage, to be closed with `match` (patterns + exhaustiveness) in a later M0 stage or by explicit user directive.

## 8. Generics

- Instantiation is **static**: `Box[Int32]` and `Box[Int64]` are distinct types; each used instantiation is checked separately (monomorphized or uniformly represented — an M0.5 representation decision that must not change checking results).
- No variance in M0.2: `List[Cat]` is not a `List[Animal]` (no subtyping exists at all, D28).
- No bounds in M0.2 — see §4 for what a `T` may be used for. Bounds arrive with `trait`.
- Generic records/enums/functions may not recursively require their own instantiation without a terminating type (`TDS-T0001` family diagnostic; precise recursive-type rules land with the memory model M0.3, since representation is at stake).

## 9. Namespaces and shadowing (resolves U7 — D30)

- **Predeclared names are immutable infrastructure:** primitive type names, container names, `Option`/`Result`/`Dynamic`, constructors `some`/`ok`/`err`, and (as keywords) `none`/`true`/`false` may not be shadowed by user bindings — `TDS-T0013`.
- **Local shadowing is allowed:** an inner `var`/`const`/parameter may shadow an outer binding of any user name; the innermost declaration wins for the rest of its scope. Parameters shadow unit-level bindings.
- Each `when`/`loop`/`for`/`each` body and plain block is a fresh scope; a loop body's bindings are per-iteration.
- Units are namespaces: `unit.item` accesses are resolved against the unit's `open` items (M0.1 §3).
- U6 (item-level selective imports) stays **open** — it is a module-system decision, re-targeted to the M0.6 review.

## 10. Diagnostics catalog (contract for M3)

Codes are assigned here so M3 and tooling can be built against stable identifiers. Message wording is illustrative, not normative.

| Code | Condition |
|---|---|
| `TDS-T0001` | unknown type name |
| `TDS-T0002` | type mismatch (expected X, found Y) — incl. forbidden `as` |
| `TDS-T0003` | cannot infer type parameter (annotate) |
| `TDS-T0004` | assignment to immutable place (const root / bare field / tuple element) |
| `TDS-T0005` | unknown label, unknown field, or unknown method |
| `TDS-T0006` | missing required field in construction |
| `TDS-T0007` | arity mismatch (call, tuple, generic argument list) |
| `TDS-T0008` | operator not defined for these operand types |
| `TDS-T0009` | condition is not `Bool` |
| `TDS-T0010` | `?` used outside Option/Result context |
| `TDS-T0011` | literal value does not fit the contextual type |
| `TDS-T0012` | return type mismatch / missing `give` / fall-off from non-Void |
| `TDS-T0013` | shadowing a predeclared name |
| `TDS-T0014` | duplicate definition in the same scope |
| `TDS-T0015` | `when` branches do not unify |
| `TDS-T0016` | item not visible (`open` missing) |
| `TDS-T0017` | unknown value identifier (D87) — a name in no enclosing scope, not imported and not predeclared |

## 11. Decision log (M0.2 additions — continues D1–D24)

| # | Decision | Rationale | Status |
|---|---|---|---|
| D25 | Default literal types `Int64` / `Float64`; context adaptation with fit check; integer literals never become floats | one predictable default; annotation-driven narrowing stays explicit and checkable | RESOLVED-M0.2 |
| D26 | Integer arithmetic is **checked**: overflow, `/0`, `%0`, bad shift **trap** (deterministic, never UB) | security-first arithmetic; wrapping must be explicit (stdlib/unsafe, M0.3/M0.5) | RESOLVED-M0.2 |
| D27 | **Zero implicit conversions**; `as` table with checked semantics (§6) | brief §4 forbids unpredictable conversions | RESOLVED-M0.2 |
| D28 | **No subtyping**; nominal records/enums, structural tuples/fn types | predictability + simple, fast checking; variance rejected with it | RESOLVED-M0.2 |
| D29 | `none` keyword + bare constructors `some`/`ok`/`err` (qualified forms remain valid) | symmetric, low-noise Option/Result surface; unshadowable | RESOLVED-M0.2 |
| D30 | Shadowing rules; predeclared names unshadowable | stable core vocabulary; flexible user scoping | RESOLVED-M0.2 |
| D31 | `when`-expressions adopted: mandatory `otherwise`, single-`end` chain, statement/expression positions disjoint | resolves U1; totality by construction; grammar-safe (verified by the prototype) | RESOLVED-M0.2 |
| D32 | Mutability = root-`var` **and** per-field `var`; tuples immutable everywhere | two-key rule keeps D20 meaningful through composition | RESOLVED-M0.2 |

## 12. What this document does NOT specify (honest boundaries)

- **Ownership/borrowing effects on typing** (moves, borrows as types, lifetimes) → **M0.3**, now specified in [`MEMORY_MODEL.md`](MEMORY_MODEL.md); §5.1's mutability rule is intentionally preliminary to that layer.
- **Effect typing** for security-sensitive operations → **M0.4**, now specified in [`SECURITY_MODEL.md`](SECURITY_MODEL.md).
- **Trap mechanism, collection representation, generic representation, `Dynamic` layout, iteration order guarantees** → **M0.5**, now specified in [`EXECUTION_MODEL.md`](EXECUTION_MODEL.md): traps are fatal with stable codes (D62, `TDS-R…`), generics are monomorphized (D56), values use uniform tagged slots (D60), and collection iteration order is deterministic — insertion order for `Map`/`Set` (D63).
- **Pattern matching (`match`), collection literals, opaque aliases, item-level imports, trait bounds** → resolved **against adoption for 1.0** in M0.6 (D79, D81, D82, D84); the syntax surface stays closed until a future language revision.
- **Any enforcement.** Nothing in this document is executed or checked anywhere yet; the catalog in §10 is a contract, not a feature.
