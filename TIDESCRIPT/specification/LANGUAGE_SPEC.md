# TIDESCRIPT — Consolidated Language Specification (M0.6)

| | |
|---|---|
| **Status** | APPROVED (design) — the M0 specification set, consolidated and reviewed |
| **Version** | 1.0-design (2026-12-13) |
| **Milestone** | M0.6 — Specification review & consolidation (brief §10) |
| **Supersedes** | the earlier index-only version of this file |
| **Normative detail** | [`GRAMMAR.ebnf`](GRAMMAR.ebnf), [`SYNTAX.md`](SYNTAX.md), [`TYPE_SYSTEM.md`](TYPE_SYSTEM.md), [`MEMORY_MODEL.md`](MEMORY_MODEL.md), [`SECURITY_MODEL.md`](SECURITY_MODEL.md), [`EXECUTION_MODEL.md`](EXECUTION_MODEL.md) |

> **HONESTY STATEMENT (brief §11).** Everything in this specification is **design**. No compiler, type checker, borrow checker, collector, capability checker, VM, runtime, native backend, or tool exists. No TideScript program has ever been executed. The only executed artifacts in the repository are three *design-verification* test suites (§16) that check grammar-level and document-level consistency — not language behavior.

This document is the **single entry point** to the TideScript specification: it states the language's rules in consolidated form and points to the normative section that carries each rule in full. Where this summary and a detail document could disagree, the **detail document wins** — and `GRAMMAR.ebnf` wins over all prose for syntax.

---

## 1. Normative hierarchy

| Rank | Document | Authority |
|---|---|---|
| 1 | [`GRAMMAR.ebnf`](GRAMMAR.ebnf) | **syntax** — complete, unambiguous EBNF |
| 2 | [`SYNTAX.md`](SYNTAX.md) | lexical rules, keyword registry, precedence, decision log, open questions |
| 3 | [`TYPE_SYSTEM.md`](TYPE_SYSTEM.md) | types, inference, conversions, Option/Result, generics |
| 4 | [`MEMORY_MODEL.md`](MEMORY_MODEL.md) | ownership, borrowing, lifetimes, allocation tiers, destruction |
| 5 | [`SECURITY_MODEL.md`](SECURITY_MODEL.md) | capabilities, effects, secrets, sandboxing, FFI |
| 6 | [`EXECUTION_MODEL.md`](EXECUTION_MODEL.md) | pipeline, typed IR, bytecode, VM behavior, native backend |
| 7 | this document | consolidated summary + review record |

---

## 2. Program structure

```tds
unit app.main;              // exactly one per file, first declaration
bring core.console;         // binds `console` -> unit core.console
bring app.helpers as help;  // alias

fn main() -> Void do        // the entry point (enforced from M1)
    console.print("hi");
end
```

- A file is `unit_decl`, then `bring` imports, then items.
- `bring` imports **whole units** (D79 — no selective item imports, no re-exports for 1.0) and binds the last path segment, or the alias.
- Items are visible outside their unit only when marked `open` (D5). Visibility violations are `TDS-T0016`.
- Import cycles are grammatical and resolved as a fixed point over declarations; a genuinely unresolvable cycle is a reported error, never a silent miscompile.
- The entry point is `fn main` in the entry unit; a program without one fails at link time.

---

## 3. Lexical structure (summary)

| Item | Rule |
|---|---|
| Identifiers | `[A-Za-z_][A-Za-z0-9_]*` — **ASCII only** (D80); no raw identifiers |
| Integer literals | decimal, optional `_` separators (must separate digits), no suffix; default type `Int64` (D25) |
| Float literals | decimal with `.` or exponent, no suffix; default type `Float64` (D25) |
| Text literals | double-quoted, UTF-8, escape sequences; no raw/multiline form (D80); no interpolation for 1.0 |
| Char literals | single Unicode scalar value |
| Comments | `//` line, `///` doc, `/* … */` nested block |
| Semicolons | **required** after unit, bring, const/var, type alias, enum variant, field, and every simple statement |
| Blocks | `do … end` — no braces anywhere in the language |
| Keywords | **42 active, 5 reserved** (§5) |

---

## 4. Declarations and statements (summary)

| Construct | Form | Rules |
|---|---|---|
| Constant binding | `const name: Type := expr;` | immutable; unit-level must be annotated |
| Variable binding | `var name: Type := expr;` | mutable; **unit-level must be annotated** (D2), locals may infer |
| Assignment | `name = expr;` | statement-only (D1); `const` assignment is `TDS-T0004` |
| Compound assign | `name += expr;` etc. | statement-only sugar |
| Function | `fn name(params) -> Type effect a.b do … end` | no overloading, no optional params (D23/D24/D83) |
| Method | declared inside a record/enum, **no receiver parameter** | receiver fields are in scope |
| Record | `record R[T] do fields; methods end` | bare field immutable, `var` field mutable (D20); `const` illegal in a body; fields may have defaults |
| Enum | `enum E[T] do case V(payload: T); end` | **named payloads only** (D7); variants referenced as `E.V` |
| Type alias | `type X = Y;` | transparent (D81 — no opaque/newtype) |
| `unsafe fn` | `unsafe fn f(…) -> T do … end` | callable only from an unsafe context (D39) |
| `foreign fn` | `foreign fn c(…) -> T from "libc";` | no body; implicitly unsafe; effect `ffi.call` (D49) |
| `security` | `security app do default deny; allow …; end` | a **policy declaration**, never a grant (D43) |

Statements: `give` (return), `when`/`otherwise` (statement **and** expression, D31), `while`, `loop`, `for` (ranges), `each` (collections), `stop`, `next`, plain `do … end` blocks, `defer do … end` (D37), `arena do … end` (D38), `unsafe do … end` (D39).

---

## 5. Keyword registry

**42 active keywords:** `unit` `bring` `const` `var` `fn` `do` `end` `give` `when` `otherwise` `loop` `while` `for` `each` `in` `stop` `next` `and` `or` `not` `true` `false` `none` `as` `record` `enum` `case` `type` `open` `security` `default` `allow` `deny` `unsafe` `managed` `shared` `defer` `arena` `mut` `effect` `foreign` `from`

**5 reserved keywords** (usable as nothing, not as identifiers): `match` `trait` `impl` `self` `capability`

**Not keywords:** type names (`Text`, `Int32`, `Option`, `List`, …) and predeclared constructors (`some`, `ok`, `err`) are predeclared identifiers that may not be shadowed (D30). The registry is **frozen at M1**; concurrency keywords were deliberately **not** reserved (D74).

---

## 6. Expressions and precedence (normative summary)

| # | Level | Operators | Associativity |
|---|---|---|---|
| 1 | assignment | `=` `+=` `-=` `*=` `/=` `%=` | right — **statement only** |
| 2 | logical or | `or` | left (short-circuit) |
| 3 | logical and | `and` | left (short-circuit) |
| 4 | comparison | `==` `!=` `<` `<=` `>` `>=` `in` | **non-associative** |
| 5 | bitwise or | `\|` | left |
| 6 | bitwise xor | `^` | left |
| 7 | bitwise and | `&` | left |
| 8 | range | `..` `..=` | **non-associative** |
| 9 | shift | `<<` `>>` | left |
| 10 | additive | `+` `-` | left (`+` concatenates `Text`) |
| 11 | multiplicative | `*` `/` `%` | left |
| 12 | unary prefix | `-` `not` | prefix |
| 13 | conversion | `as` | left (binds tighter than unary) |
| 14 | postfix | call, index, member, tuple `.0`, propagate `?`, borrow `&`/`&mut` | left (highest) |

Comparison and range chaining are syntax errors. Bitwise binds tighter than comparison (Go-style).

---

## 7. Type system (summary)

**Primitives:** `Int8/16/32/64`, `UInt8/16/32/64`, `Float32/64`, `Bool`, `Char`, `Text`, `Void`, `Dynamic`.

**Compound:** records (nominal), enums (nominal), tuples and function types (structural), `Array[T]`, `List[T]`, `Set[T]`, `Map[K,V]`, `Option[T]`, `Result[T,E]`, transparent aliases.

| Rule | Decision |
|---|---|
| Default literal types | `Int64` / `Float64`; integer literals never adapt to floats (D25) |
| Implicit conversions | **none**; `as` is the only conversion and it is checked (D27) |
| Integer arithmetic | **checked** — overflow, `/0`, `%0`, bad shift **trap** (D26) |
| Subtyping | **none** (D28) |
| Mutability | root-`var` **and** per-field `var`; tuples immutable (D32) |
| Option/Result | `none` keyword literal; bare `some`/`ok`/`err`; `?` propagation (D29, D73) |
| Generics | square-bracket parameters/application; **monomorphized** at runtime (D56) |
| Shadowing | locals may shadow; predeclared names may not (D30) |

---

## 8. Memory model (summary)

| Tier | Syntax | Handle | Destruction | Cycles |
|---|---|---|---|---|
| Owned (default) | `Point(x: 1.0)` | `Point` | deterministic at scope exit, reverse order | impossible |
| Shared | `shared Point(x: 1.0)` | `Shared[Point]` | deterministic on last handle drop | **leak** (documented) |
| Managed | `managed Point(x: 1.0)` | `Managed[Point]` | nondeterministic (GC) | collectable |

- One owner at a time; assignment/argument/`give` **move** move-types; Copy-ness is structural; `Text` is not Copy; **no implicit clone** (D33–D35, D41).
- Borrows: `&e` shared, `&mut e` exclusive; one exclusive borrow, no mutation while borrowed; borrows may not outlive their owner (D36, D42).
- `defer do … end` runs LIFO on every scope exit; `arena do … end` bulk-frees a region and forbids escapes (D37, D38).
- `unsafe` blocks and `unsafe fn` suspend the guarantees; `unsafe fn` is callable only from an unsafe context (D39).
- Lifetimes are inferred; no lifetime annotations in 1.0 (D75). The raw-pointer API is fixed by D76.

---

## 9. Security model (summary)

**Three layers:** (A) language-level safety (ownership, borrowing, checked arithmetic — static, unenforced today); (B) capability permissions; (C) runtime isolation.

- A `security` block declares a **policy**; the effective permission set is `host_grant ∩ unit_policy` — a declaration is never an OS grant (D43).
- Capabilities are `Capability[K]` runtime handles (Copy), delegated by narrowing, verified **at the point of use**, and revocable instantly for every copy (D44–D46).
- Effects make security-relevant operations auditable: inferred effect sets plus explicit `effect` lists, checked statically against policy and at runtime against the grant (D52).
- Secrets: `Secret[T]`, explicit `reveal`/`redact`, zeroized on drop, never present in diagnostics (D48).
- Randomness comes from the **OS CSPRNG** only; cryptography comes exclusively from vetted libraries (RustCrypto family) exposed through stdlib (D50).
- FFI: every `foreign fn` is implicitly unsafe, unit-level only, and carries `ffi.call`; no unwinding across the boundary (D49).
- Sandbox: filesystem, network, memory, execution, capability, and process boundaries — with an honest per-platform limitations table (D51, D67).

---

## 10. Execution model (summary)

```
source → lexer → parser → AST → semantic analysis → type checking → typed IR
                                                                   ├→ bytecode → VM
                                                                   └→ native backend → executable
```

- The two paths share the whole front end and the typed IR; they diverge only afterwards (D54, D55).
- Bytecode is a versioned `.tbc` container with a content hash and a strippable debug section; bundles are `.tprog` (D58).
- The VM is a stack machine with explicit frames; values are uniform 16-byte tagged slots; generics are monomorphized (D56, D57, D60).
- **Traps** are the only runtime-error mechanism: deterministic unwinding that runs destructors and `defer` cleanups, a stable code, a source location, and termination — not catchable in user code (D62).
- Iteration order is deterministic (arrays/lists by index, maps/sets by insertion order) and floating point is strict IEEE-754 (D63, D64).
- The native backend targets **LLVM IR**, AOT only, and must satisfy an explicit **parity contract** with the VM before parity may be claimed (D69, D70, D71).

---

## 11. Diagnostics index

| Family | Range | Meaning | Defined in |
|---|---|---|---|
| `TDS-L` | 0001–0009 | lexical diagnostics — tokens, literals, comments | [`SYNTAX.md`](SYNTAX.md) §16.1 |
| `TDS-P` | 0001–0007 | syntactic diagnostics — grammar productions | [`SYNTAX.md`](SYNTAX.md) §16.2 |
| `TDS-T` | 0001–0016 | compile-time type diagnostics | [`TYPE_SYSTEM.md`](TYPE_SYSTEM.md) §10 |
| `TDS-B` | 0001–0010 | ownership/borrow diagnostics (B0010 is a runtime class) | [`MEMORY_MODEL.md`](MEMORY_MODEL.md) §11 |
| `TDS-S` | 0001–0010 | security/effect/sandbox diagnostics (S0003/S0009/S0010 fire at runtime) | [`SECURITY_MODEL.md`](SECURITY_MODEL.md) §10 |
| `TDS-R` | 0001–0012 | runtime traps and runtime-service errors | [`EXECUTION_MODEL.md`](EXECUTION_MODEL.md) §9.1 |

Codes are stable: a code's condition never changes meaning silently. The
consistency checker verifies the catalogs mechanically (§16).

---

## 12. Consolidated decision index (D1–D87)

Decisions are logged in full in [`SYNTAX.md`](SYNTAX.md) §10; the grouping below is for orientation only.

| Area | Decisions | Milestone |
|---|---|---|
| Syntax & lexical (declarations, blocks, precedence, visibility, generics, literals) | D1–D24 | M0.1 |
| Types (literal typing, checked arithmetic, conversions, subtyping, Option/Result, shadowing, `when`-expressions, mutability) | D25–D32 | M0.2 |
| Memory (allocation tiers, Copy-ness, moves, borrows, destruction, arenas, unsafe, GC, clone, lifetimes) | D33–D42 | M0.3 |
| Security (policy-vs-grant, capabilities, revocation, secrets, FFI, crypto, sandbox parity, effects, auth) | D43–D53 | M0.4 |
| Execution (pipeline, typed IR, generics representation, VM, artifacts, encoding, values, frames, traps, iteration, numerics, runtime duties, observability, native backend, parity) | D54–D71 | M0.5 |
| Review resolutions (aliasing of shared handles, `none` literal, concurrency, lifetimes, raw-pointer API, `capability`, policy literals, imports, identifiers, aliases, collection literals, optional params/overloading, `match`, CLI surface) | D72–D85 | M0.6 |
| Implementation resolutions (diagnostic family naming — `TDS-P` for parse) | D86 | M2 |
| Implementation resolutions (unknown value identifier — `TDS-T0017`) | D87 | Batch 2 (M3 foundation) |

---

## 13. Open questions (U1–U22)

| Status | Items |
|---|---|
| **Resolved** | U1–U5, U7, U10 (M0.2), U6, U8, U9, U11–U18 (M0.6) |
| **Open — M4** | U19 (opcode table and `.tbc` layout), U21 (tail-call/deep-recursion policy) |
| **Open — M4/M6** | U20 (`rtlib` API shape) |
| **Open — M3** | U22 (unit-level item order dependence; the current analyzer is whole-unit/order-independent for item lookup and records this as an implementation assumption, not an approved language decision) |

No question in the table is silently answered in prose; the full table with options, recommendations, and statuses is in [`SYNTAX.md`](SYNTAX.md) §11.

---

## 14. Language identity (non-negotiable)

TideScript is **not** a renamed Python, Rust, Go, Java, or JavaScript. Its identity is the combination of: `do … end` blocks with no braces, `unit`/`bring` modules, `give` for returns, `when`/`otherwise` with mandatory `otherwise`, `:=` declares vs `=` reassigns, word-form logic operators, `none`-based Option (no `null`), a deny-by-default `security` block that is part of the language, an ownership/borrowing default with explicit `shared`/`managed` tiers, and `defer`/`arena` as first-class cleanup constructs.

---

## 15. Change control

1. The grammar is normative; a change to `GRAMMAR.ebnf` requires a new decision number, a prototype update, and a conformance case.
2. Keyword additions are a **major** change: the registry is frozen at M1 (D74 keeps concurrency keywords unreserved precisely so the freeze is meaningful).
3. Any change to a diagnostic code's *condition* is breaking; wording changes are not.
4. The milestone gates stand: M1 implementation starts only after **M0.6 review approval**, and M1+ claims must be backed by real code and real tests.

---

## 16. Verification status (what has actually been executed)

| Suite | Command | Latest result | What it proves |
|---|---|---|---|
| Syntax conformance corpus | `cd compiler && cargo test -p tds-parser --test conformance` | **45/45 pass** (17 valid, 28 invalid) | the Rust parser accepts/rejects token streams exactly as the grammar requires, with the expected `TDS-P` code for every invalid case |
| Negative grammar corpus | `cd compiler && cargo test -p tds-parser --test negative` | **7/7 pass** | the seven deliberately broken programs are rejected with the expected code |
| Production coverage | `cd compiler && cargo test -p tds-parser --test production_coverage` | **6/6 pass** (119 productions) | **every** EBNF production has a Rust function and an AST node; the table cannot drift from the grammar |
| Documentation examples | `cd compiler && cargo test -p tds-parser --test doc_examples` | **all examples behave as documented** (23 blocks, 1 conceptual skip) | every `tds` block in the documents matches the grammar |
| Error recovery | `cd compiler && cargo test -p tds-parser --test recovery` | **5/5 pass** | one parse reports every syntax error in a file, not just the first, and never swallows a block closer |
| Specification consistency | `python3 tests/spec/check_spec_consistency.py` | **all checks pass** (D1–D87, U1–U22, 65 diagnostic codes, 42+5 keywords, links) | the documents agree with each other and with the Rust keyword registry |
| Semantic analyzer | `cd compiler && cargo test -p tds-sema` | **32/32 pass** | name resolution, scopes, foundational type rules, exact diagnostic codes, and graceful degradation for deferred features |
| Full Rust workspace | `cd compiler && cargo test` | **107/107 pass** | lexer, parser, AST, semantic analyzer, documentation examples and the `tide` binary all pass together |

None of these execute a TideScript program. The foundational semantic analyzer is implemented; the full type system, memory/security/effect checkers and all backends are not. See §17.

---

## 17. What is NOT implemented (explicit list)

- A Rust **lexer** (M1, tested), **parser + AST** (M2, tested), and **foundational semantic analyzer** (Batch 2, tested) exist. There is still **no complete type checker, no borrow checker, and no execution engine** in Rust. The Python prototype was archived in M2 (`tests/grammar/archive/`).
- Name resolution, scope handling, foundational inference and `as`-conversion checking exist in `tds-sema`; the complete type system (including full generic instantiation and unspecified stdlib APIs) is not implemented.
- No borrow checker, move tracking, refcounting, collector, arenas, or drop machinery.
- No capability checker, effect checker, secret store, sandbox, crypto binding, or FFI marshalling.
- No bytecode emitter, VM, runtime library, native backend, or linker.
- The `tide` CLI lexes, parses, and runs foundational semantic analysis (`check`, `emit tokens`, `emit ast`); `build`, `run`, `test`, `fmt`, and `doc` are **not implemented** and say so. There is no `tpm` package manager, LSP server, formatter, debugger, or documentation generator.
- No executed TideScript program has ever existed.

Implementation began at **M1** after the user approved the M0.6 review (2026-12-13). M1 delivers the lexer and the toolchain foundation; M2 delivers the parser and the AST; Batch 2 delivers name resolution and the foundational semantic checker. See `REPORTS/BATCH2-SEMANTIC-ANALYSIS-REPORT.md`.
