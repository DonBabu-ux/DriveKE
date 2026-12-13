# TIDESCRIPT — Memory Model Specification (M0.3)

| | |
|---|---|
| **Status** | APPROVED (design) — nothing here is enforced; the checker/runtime arrive at M3/M4 |
| **Milestone** | M0.3 — Memory model (brief §10, §5) |
| **Depends on** | [`SYNTAX.md`](SYNTAX.md) (M0.1), [`TYPE_SYSTEM.md`](TYPE_SYSTEM.md) (M0.2) |
| **Version** | 0.3.0-m0.3 (2026-12-13) |

This document defines TideScript's hybrid memory model: ownership, borrowing, lifetimes, managed memory, shared ownership, arenas, unsafe operations, and resource destruction — plus the syntax surface each needs.

**Standing honesty note (brief §5):** *no memory-safety claim is made here.* Nothing in this document is implemented or checked. Every rule below is a contract for M3 (borrow checker) and M4 (VM/runtime). Until a checker enforces them, TideScript does not prevent use-after-free, double-free, or dangling references — it merely specifies how it will.

---

## 1. Design goals and tiers

The brief requires a hybrid: ownership/borrowing by default, managed memory for shared/cyclic graphs, and controlled unsafe escape hatches. TideScript therefore has **three allocation tiers**, selected at the allocation site:

| Tier | Allocation syntax | Handle type | Ownership | Destruction | Cycles |
|---|---|---|---|---|---|
| **Owned** (default) | `Point(x: 1.0)` | `Point` | unique; moves on assignment | deterministic, at scope exit | impossible (no sharing) |
| **Shared** (reference-counted) | `shared Point(x: 1.0)` | `Shared[Point]` | shared via counted handles | deterministic when the last handle drops | **leak** (documented limitation) |
| **Managed** (tracing GC) | `managed Point(x: 1.0)` | `Managed[Point]` | shared via GC handles | **nondeterministic** (GC timing) | collectable |

The *type* of a value is the type of its contents (`Point`); the *tier* is a property of the storage. `Managed[Point]` and `Shared[Point]` are distinct types from `Point`; `Point` and `Shared[Point]` values are not interchangeable without an explicit, specified operation (none exists for M0.3 — see §9).

## 2. Ownership and moves (D33, D34, D35)

- Every value has exactly **one owner** at any time. Assignment, argument passing, and `give` of a *move type* **move** ownership; the source becomes moved-from and is unusable afterwards (`TDS-B0001`).
- **Copy types** are duplicated instead of moved. Copy-ness is structural:
  - primitives (`Int*`, `UInt*`, `Float32/64`, `Bool`, `Char`) are Copy;
  - references (`&T`, `&mut T`), `Shared[T]`, `Managed[T]` handles, and `Void` are Copy;
  - a tuple, record, or enum is Copy **iff all** its components are Copy (recursively);
  - `Text` is **not** Copy (it owns a buffer) — a `Text` assignment moves it.
- `var` vs `const` (TYPE_SYSTEM.md §5.1) controls **mutability of the place**, not ownership. A `const` binding still owns its value; assigning to it is `TDS-T0004`.
- **No implicit clone (D41).** Duplicating a move value requires an explicit, user-defined `clone` method on that type; the language provides none automatically.
- Moving out of a **borrowed** place or out of a **collection element** is prohibited (`TDS-B0002`).

### Example

```tds
record Point do
    x: Float64;
    y: Float64;
end

fn take(p: Point) -> Void do
    give;
end

fn main() -> Void do
    var p := Point(x: 1.0, y: 2.0);   // p owns the point
    take(p);                          // p is MOVED into the call
    // p.x = 5.0;                    // error TDS-B0001: use after move
end
```

## 3. Borrowing (D36)

Two borrow forms, both expression prefixes:

```tds
var total: Int64 := 0;
var view := &total;        // shared borrow (read-only)
var slot := &mut total;    // exclusive borrow (read/write)
slot += 1;                 // mutates `total`
```

- `&e` creates a **shared** borrow; `&mut e` creates an **exclusive** borrow. Both are Copy, short-lived values (D34).
- **Aliasing rules:** any number of shared borrows may coexist; an exclusive borrow requires that no other borrow (shared or exclusive) of the same place be live, and no mutation of that place may occur while any borrow is live. Violations: `TDS-B0003` (borrow conflict), `TDS-B0004` (mutation while borrowed).
- A borrow may not outlive its owner: returning `&local` from a function is `TDS-B0005` (borrow escapes). Borrows of `let`-scope locals cannot be returned, stored in longer-lived structures, or captured by a closure that outlives the scope.
- Borrowing does **not** change ownership: the owner still owns the value and still drops it at scope end.
- Borrows of fields (`&p.x`) and of collection elements (`&xs[0]`) follow the same rules; the borrow is invalidated by any mutation that could conflict.

## 4. Lifetimes (D42)

- Lifetimes are **inferred**, not written. There are no lifetime parameters or annotations in M0.3 (they remain a future possibility; adding them later is a grammar change, so U15 is recorded as open).
- Inference rule (non-normative summary): a borrow's lifetime is the shortest region in which it may still be used — the enclosing scope, or the function call in which it is passed.
- A value's destructor may not run while a live borrow of it exists: the borrow checker extends the owner's drop point to cover its borrows.
- Lifetimes interact with `defer` (§5) and arenas (§7) as documented there.

## 5. Resource destruction and `defer` (D37)

- **Owned values are dropped deterministically** at the end of their owning scope, in **reverse declaration order** (last declared drops first), regardless of how control left the scope (`give`, `stop`, `next`, or normal completion).
- A type may define a destructor: `fn drop() -> Void do … end` inside a record/enum body. It runs when the value is dropped (owned tier) or when the last handle is released (shared tier). For the managed tier, destructors run **eventually, at an unspecified time** (M0.4/M0.5 may restrict this further) — managed code must not depend on timely destruction.
- `defer` blocks give explicit, scoped cleanup with deterministic timing:

```tds
fn load() -> Text do
    var handle: File := open_file("./data.txt");
    defer do
        handle.close();
    end
    give handle.read_all();
end
```

  `defer` blocks run in **LIFO order** when the enclosing scope exits, including on early exit via `give`/`stop`. A `defer` block may move the values it captured (it owns its captured state).
- A `defer` block inside a loop body runs at the end of **each iteration**, not at function exit.

## 6. Shared ownership (D40)

- `shared T(...)` allocates a reference-counted object and yields a `Shared[T]` handle. Handles are Copy and may be stored, passed, and compared for identity only (`is_same` — pointer identity is not observable through `==`; `==` compares contents per TYPE_SYSTEM.md §5.5).
- The object is destroyed when the **last handle** drops — deterministic, and independent of GC timing.
- **Limitation (documented, not a bug):** reference cycles (`a` holding a `Shared` handle to `b` and vice versa) **leak**; the counts never reach zero. Use `managed` for cyclic graphs.
- `Shared` objects may be mutated only through `&mut` borrows of the handle's target, subject to the aliasing rules of §3 — reference counting does **not** grant interior mutability.
- **M0.6 clarification (D72):** such a borrow is a borrow of the **target object**, not of the handle. Two copies of the same `Shared[T]` handle therefore still conflict with each other — copying a handle does not create a second mutable path to the object. The same rule applies to `Managed[T]`.

## 7. Managed memory and the collector (D40)

- `managed T(...)` allocates a garbage-collected object and yields a `Managed[T]` handle. Handles are Copy.
- **Collector:** a **tracing, non-moving, mark-and-sweep** collector over precise roots (VM stack, globals, live handles). Rationale: cycles must be collectable (§1), and precise roots avoid conservative-retention surprises.
  - *Generational promotion* and *incremental sweeping* are permitted optimizations provided observable semantics are unchanged (no moving ⇒ references stay valid).
  - Collection timing is **unspecified**; allocation may trigger a collection at any allocation site.
- **Destruction is nondeterministic** for managed objects (§5). Code requiring deterministic cleanup must use `defer` or the `shared` tier.
- Managed objects may participate in cycles freely; the collector reclaims them when unreachable.
- `Dynamic` values (§2.4 of TYPE_SYSTEM.md) are stored in managed storage.
- Memory limits, collection pauses, and heap exhaustion behavior are **runtime** concerns (M0.5) with **security** implications (M0.4) — they are not decided here; the honest statement is that this document defines *semantics*, not *limits*.

## 8. Memory regions and arenas (D38)

```tds
fn build() -> Void do
    arena do
        var scratch := Point(x: 0.0, y: 0.0);
        // ... scratch and any arena allocations are freed when this block ends
    end
end
```

- `arena do … end` creates a **region**: allocations made inside it are freed together when the block ends, in bulk, without per-value destructors (documented: arena contents are dropped without running `drop` hooks — use `defer` when destruction matters).
- Values **cannot escape** the arena: returning an arena-allocated value, storing it in a longer-lived structure, or borrowing out of it is `TDS-B0006`.
- Arena allocation is explicit: `arena` values are created with the ordinary syntax inside the block and are arena-owned by definition; no separate `arena_new` function is needed.
- Arenas may nest; inner arenas are freed first.
- Arena lifetime is strictly lexical — an arena does not outlive its block.

## 9. Unsafe operations (D39)

- `unsafe do … end` blocks and `unsafe fn` declarations mark code where the compiler's guarantees are deliberately suspended.
- Inside an unsafe context the following become available (the **raw API surface is provisional** — U16):
  - raw pointers (`RawPtr[T]`) obtained via the prelude's `addr_of(x)` helper — **the API surface is now fixed by D76** (`addr_of`, `ptr_null`, `ptr_read`, `ptr_write`, `ptr_offset`, `ptr_is_null`; the earlier provisional `raw_ptr_of` spelling is dropped in favour of `addr_of`);
  - unchecked reads/writes through raw pointers;
  - raw copies of move values (bypassing move semantics).
- **What unsafe may break:** use-after-free, double-free, dangling references, data races through aliased raw pointers, buffer overruns, and invariant violations of types whose invariants the compiler relies on.
- **What unsafe may not do:** change the *static* type rules (no unchecked conversions, no implicit conversions), bypass the visibility model, or escape a `Dynamic` check without `as`.
- An `unsafe fn` may be called **only** from an unsafe context (or from another `unsafe fn`); calling it from safe code is `TDS-B0007`.
- **Audit discipline (policy, not tooling):** every `unsafe` region is expected to carry a comment stating the invariant it upholds and the conditions under which it is safe. The formatter/linter (M5) should flag unsafe regions lacking such a comment. Until that tooling exists, this is a convention, not an enforced rule — stated honestly.
- Unsafe code makes the whole program untrustworthy: memory-safety guarantees of TideScript hold **only** for programs whose unsafe regions are correct. This is the standard, honest framing.

## 10. Interaction with the type system (M0.2)

- The type system is unchanged: ownership and borrowing are **not** part of a type's identity; they are properties of *places* and *uses*.
- The M0.2 mutability rule (D32: root-`var` **and** per-field `var`) is the *first* gate; the borrow checker adds a second gate on top:
  1. mutability (TDS-T0004 family) — is the place writable at all?
  2. liveness/aliasing (TDS-B0003/B0004) — may it be written *right now*?
- `Option[T]`/`Result[T, E]` payloads follow the ownership rules of their contents: `some(p)` where `p: Point` **moves** `p` into the Option.
- `Text` is not Copy; passing a `Text` to a function moves it unless it is borrowed (`&text`).
- `Dynamic` values are stored in managed storage; moving a `Dynamic` moves the box, not the contents.

## 11. Diagnostics catalog (contract for M3)

| Code | Condition |
|---|---|
| `TDS-B0001` | use of a value after it was moved |
| `TDS-B0002` | cannot move out of borrowed content or a collection element |
| `TDS-B0003` | conflicting borrows (exclusive vs shared/other exclusive) |
| `TDS-B0004` | mutation of a place while it is borrowed |
| `TDS-B0005` | borrow may outlive its owner (escaping borrow) |
| `TDS-B0006` | arena-allocated value escapes its arena |
| `TDS-B0007` | call to an `unsafe fn` outside an unsafe context |
| `TDS-B0008` | destructor (`drop`) obligations conflict (e.g. moved-out field at drop time) |
| `TDS-B0009` | unsafe region missing the required audit comment (lint; M5 tooling) |
| `TDS-B0010` | managed/shared handle used after its target was released (runtime class; M5) |

## 12. Syntax surface added by M0.3

| Construct | Form | Status |
|---|---|---|
| Shared allocation | `shared Point(x: 1.0)` → `Shared[Point]` | new keyword `shared` |
| Managed allocation | `managed Point(x: 1.0)` → `Managed[Point]` | keyword `managed` (was reserved in M0.1) |
| Shared borrow | `&e` | new prefix form |
| Exclusive borrow | `&mut e` | new prefix form |
| Scoped cleanup | `defer do … end` | keyword `defer` (was reserved in M0.1) |
| Arena/region | `arena do … end` | new keyword `arena` |
| Unsafe function | `unsafe fn f(…) -> T do … end` | `unsafe` was already reserved/active for blocks |

Grammar changes are listed in `GRAMMAR.ebnf` (D33–D39 notes). The keyword registry grows from 34 to **39 active** keywords (`managed`, `defer` activated; `shared`, `arena`, `mut` added), leaving **6 reserved** (`match`, `trait`, `impl`, `self`, `capability`, `effect`).

## 13. Decision log (M0.3 additions — continues D1–D32)

| # | Decision | Rationale | Status |
|---|---|---|---|
| D33 | Three tiers: owned (default), `shared` (refcount), `managed` (GC); tier chosen at the allocation site; tier-specific handle types | hybrid per brief §5; cycles need GC, shared ownership needs determinism | RESOLVED-M0.3 |
| D34 | Copy-ness is structural (primitives, references, handles, Void; aggregates iff all components Copy); `Text` is not Copy | predictable, derivable, no `derive` machinery | RESOLVED-M0.3 |
| D35 | Moves on assignment/argument/`give`; moved-from values are unusable (`TDS-B0001`) | ownership must be enforced to mean anything | RESOLVED-M0.3 |
| D36 | `&e` / `&mut e` borrows; Rust-style aliasing rules; one exclusive borrow, mutation-while-borrowed forbidden | standard, checkable aliasing model | RESOLVED-M0.3 |
| D37 | Deterministic drop at scope exit (reverse order) + `defer do … end` (LIFO, runs on early exit, per-iteration in loops) | deterministic destruction required by brief §5 | RESOLVED-M0.3 |
| D38 | `arena do … end` regions: bulk free at block end, no escaping values, destructors skipped | memory regions/arenas per brief §5 | RESOLVED-M0.3 |
| D39 | `unsafe` blocks and `unsafe fn`; unsafe fns callable only in unsafe context; audit-comment convention (lint at M5) | controlled escape hatch per brief §5 | RESOLVED-M0.3 |
| D40 | Managed tier = tracing mark-and-sweep, precise roots, non-moving; nondeterministic destruction; `shared` cycles leak | cycles must be collectable; honesty about timing | RESOLVED-M0.3 |
| D41 | No implicit clone; user-defined `clone` required | avoids hidden cost and surprise aliasing | RESOLVED-M0.3 |
| D42 | Lifetimes inferred; no lifetime annotations in M0.3 (U15 open); owner drop postponed while borrowed | simplest complete model for now; syntax left open for a future decision | RESOLVED-M0.3 |

## 14. What this document does NOT specify (honest boundaries)

- **Layout and representation** of any type in memory; stack vs heap decisions for owned aggregates; string representation beyond "owned buffer" — **partly resolved in M0.5**: value slots and the 16-byte tagged representation are fixed (D60), `Text` is immutable UTF-8 (D64), and ownership mechanics are assigned to the runtime (D65). What remains open: exact struct field layout/ordering, alignment, and collector-internal data structures (M4).
- **Threading, data races, `Send`/`Sync`-style properties** — concurrency is not designed yet (U8), so race-freedom claims are **not** made; brief §6A's "where the memory model permits prevention" is currently limited to single-threaded aliasing rules.
- **Effects of the security model** on allocation (e.g. allocation limits, allocation-side capabilities) — **M0.4**.
- **Sandbox/heap limits and GC tunables** — M0.4/M0.5.
- **Raw-pointer API details** beyond the provisional surface in §9 (U16) and **lifetime annotation syntax** (U15).
- **Any enforcement.** No borrow checker, no collector, no drop machinery exists yet; §11 is a contract, not a feature.
