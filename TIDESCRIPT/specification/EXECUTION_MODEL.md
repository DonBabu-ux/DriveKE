# TIDESCRIPT — Execution Model Specification (M0.5)

| | |
|---|---|
| **Status** | APPROVED (design) — nothing here is implemented, compiled, or executed |
| **Milestone** | M0.5 — Execution model (brief §10, §7) |
| **Depends on** | [`SYNTAX.md`](SYNTAX.md), [`TYPE_SYSTEM.md`](TYPE_SYSTEM.md), [`MEMORY_MODEL.md`](MEMORY_MODEL.md), [`SECURITY_MODEL.md`](SECURITY_MODEL.md) |
| **Version** | 0.5.0-m0.5 (2026-12-13) |

This document specifies TideScript's execution architecture: the compilation pipeline, the typed IR, the bytecode container and instruction families, VM behavior, the runtime's responsibilities (memory, capabilities, sandboxing, secrets, FFI), and the architecture of the future native backend.

**Standing honesty note (brief §11):** *no execution guarantee is claimed here.* No compiler, no bytecode, no VM, no runtime, and no native backend exist. Nothing in this document has been executed. Every rule below is a contract for M1–M6, and each one becomes a claim only when code implements it and a test exercises it.

---

## 1. Design goals

1. **One semantics, two backends.** The VM and the native backend must implement the *same* observable behavior (D66). The language's semantics are fixed by the typed IR, not by either backend.
2. **VM first.** The brief fixes this order (brief §2, §7): the VM pipeline is built and stabilized before any native backend work begins.
3. **Security boundaries are runtime responsibilities, not conventions.** Capability checks, sandbox limits, and secret hygiene are enforced by the runtime at well-defined points (D64).
4. **Determinism.** For a defined program, the same inputs produce the same results, the same collection iteration order, and the same diagnostics — on every backend (D63 iteration order, D64 numeric semantics; artifact-level reproducibility in D58).
5. **Honest failure.** Every runtime error is a *trap* with a stable diagnostic code and a source location where one exists. No undefined behavior, no silent coercion, no "it printed something" as a substitute for a specification.

---

## 2. Pipeline overview

Both execution paths share the entire front end and the typed IR.

```
                    ┌──────────────────────────────────────────────┐
TideScript source → │ Lexer → Parser → AST                         │
(.tds)              │        ↓                                      │
                    │ Semantic analysis (name resolution, units,    │
                    │ visibility, effects, ownership facts)         │
                    │        ↓                                      │
                    │ Type checking (M0.2 rules) → Typed IR (M0.5)  │
                    └───────────┬──────────────────────┬───────────┘
                                │                      │
                 Typed IR → Bytecode → VM       Typed IR → Native backend
                 (.tbc units → .tprog bundle)  → executable (+ rtlib)
                                │                      │
                                └──────► shared runtime library (rtlib)
```

- **VM path (first, brief §7):** `Source → Lexer → Parser → AST → Semantic analysis → Type checking → Typed IR → Bytecode → TideScript VM`.
- **Native path (later, M6):** `Source → Lexer → Parser → Semantic analysis → Type checking → Typed IR → Native backend → Executable`.

The two paths differ **only after the typed IR**. Everything a program can observe — typing, traps, ownership effects, capability checks, iteration order, numeric results — is decided before the split.

### 2.1 Stage responsibilities

| Stage | Owns | Does not own | Milestone |
|---|---|---|---|
| Lexer | tokens, spans, comments, literal forms, keyword classification | semantics | M1 |
| Parser | AST exactly per `GRAMMAR.ebnf`, syntax diagnostics, error recovery | types, names | M2 |
| Semantic analysis | unit graph, name resolution, visibility (`open`), method/field resolution, inference, effect inference, ownership/move facts, constant evaluation | code generation | M3 |
| Type checking | M0.2 rules, conversions, generics, Option/Result | runtime behavior | M3 |
| Typed IR | fully typed, explicit conversions, effect summaries, ownership annotations | machine layout | M3/M4 |
| Bytecode emitter | encode typed IR into the `.tbc` container | policy decisions | M4 |
| VM | executes bytecode; owns runtime services | language-level checks (those are compile-time) | M4 |
| Native backend | lowers typed IR to machine code; links `rtlib` | language-level checks | M6 |

### 2.2 Build artifacts

| Artifact | Extension | Contents |
|---|---|---|
| Unit bytecode | `.tbc` | compiled code, constants, type descriptors, debug spans, effect tables for one unit |
| Program bundle | `.tprog` | all units of a program + manifest + policy digest + entry point |
| Native executable | platform-native | AOT binary linked with `rtlib` (M6) |
| Native library | platform-native | AOT shared object for `foreign fn` targets (M6) |

`.tbc` and `.tprog` are **internal formats**, not a public API; they may change before 1.0 as long as the version field (D58) is bumped and the change is documented.

---

## 3. Typed IR

The typed IR is the **contract between the front end and the backends**. It is the single place where the language's semantics are made explicit enough to compile two ways.

### 3.1 Properties

- **Fully typed.** Every value carries a static type. No implicit conversions exist (D27), so the IR contains exactly the conversions the source requested (`as`), each tagged as checked or unchecked-by-contract.
- **No source-level abstraction left.** `when` chains, `?`, `each`, labeled construction, and `defer` are **lowered** into IR constructs before the split: there is no "when node" in the IR, only branches.
- **Effects are attached to functions and calls** (D55). Each IR function carries its *inferred effect set* and each call site carries the effect being exercised, so both backends know where a capability check is required.
- **Ownership facts are attached to values** (D55): each value-producing instruction declares whether it yields an *owned*, *borrowed*, *copied*, or *handle* value, and each use site declares a *move* or a *borrow*. This lets the backends implement moves, refcount updates, and drop scheduling identically.
- **Control flow is explicit:** basic blocks with terminators (branch, conditional branch, return, trap, switch on discriminant), and structured constructs (`when`, loops) lowered into blocks. `defer` blocks are lowered into a **scope-exit cleanup chain** attached to the block (§3.4).

### 3.2 Generic instantiation (D56)

- **Monomorphization.** Each used instantiation of a generic type or function is compiled separately (`Map[Text, Int64]` and `Map[Text, Text]` are distinct IR functions). Rationale: no boxing, direct representation for the memory tiers, and the same static typing in both backends.
- `Dynamic` is the one uniform type: values are boxed into managed storage (M0.3 §7) and carry a runtime type tag.
- Cost: code size. Accepted; a future "uniform representation" mode is possible but is **not** part of M0.5, and changing it later must not change any checking result (M0.2 §8).

### 3.3 Function signatures in IR

An IR function records: parameter types and modes (owned/borrowed/copy), return type, effect set, local-slot count, whether it captures an environment, and whether it may trap.

### 3.4 `defer`, `arena`, and scope exits (D55)

- `defer do … end` lowers to a **cleanup chain**: the block's exit edges (normal completion, `give`, `stop`, `next`, and trap unwinding) all run the chain's cleanup code in LIFO order before leaving the scope (M0.3 §5).
- `arena do … end` lowers to an arena-push/arena-pop pair on the scope's exit edges; the pop frees the region in bulk.
- Owned values that are still live at scope exit are dropped in reverse declaration order — the compiler emits explicit drop calls, so the runtime never has to guess.

---

## 4. Bytecode architecture

### 4.1 Container format (D58)

A `.tbc` file is a versioned binary container:

| Section | Contents |
|---|---|
| Header | magic `TDSB`, format version, target platform tag, compiler version string, section table, content hash |
| Code | function bodies: instruction streams + frame metadata |
| Constants | integer/float/text/char constant pools |
| Types | runtime type descriptors (for `Dynamic`, pattern dispatch, `as` checks, collection element types) |
| Strings | UTF-8 string pool (shared text constants) |
| Effects | per-function effect sets and per-call effect tags |
| Security | the unit's declared policy (normalized form) + policy digest |
| Debug | source spans, local names, line tables — **strippable** |

Rules:

- The **content hash** covers the code/constants/types/effects sections and is verified when the file is loaded; a mismatch is a hard error (`TDS-R0011`).
- The **format version** is checked by the VM. A bundle built by a newer compiler is **rejected with a clear message**, never half-executed.
- The **policy digest** binds the unit's declared policy to the artifact. If the runtime's effective grant/policy combination is loaded from elsewhere, the mismatch is reported.

### 4.2 Instruction encoding (D59)

- A **stack machine** with explicit frames (D57). Justification: the simplest correct implementation in Rust, the clearest trap/frame bookkeeping, and the easiest mapping from the structured IR. A register machine is a possible later optimization, but it would change the artifact format — so it is not designed now.
- Instructions are fixed-size records: a 1-byte opcode plus a small fixed operand payload; wide operands (constants, branch targets) are indices into the constant/code tables. The encoding is little-endian and platform-independent.
- Branches use **relative offsets** within a function to keep code position-independent (no absolute addresses baked into the file).
- The opcode table is finalized in **M4** together with the VM implementation and its tests. M0.5 fixes the *families* and the *encoding rules*, not the final numbers.

### 4.3 Value representation (D60)

A uniform **16-byte value slot**:

| Part | Size | Purpose |
|---|---|---|
| Tag | 1 byte | kind: integer, float, bool, char, unit, pointer (aggregate/text/list/map), handle (shared/managed), capability, function, enum discriminant |
| Payload | 8 bytes | inline value bits (integer, float bits, bool) or a heap pointer/handle reference |
| Reserved | 7 bytes | padding + future use (kept zero in v1) |

Consequences:

- Small integers and floats are stored **inline** — no allocation for arithmetic.
- Aggregates (records, enums with payloads, `Text`, collections) are **heap-allocated** and referenced by pointer; the pointer carries a generation/handle identity where required.
- `Text` is an immutable UTF-8 buffer (pointer + length) — never NUL-terminated implicitly (M0.4 §8.2).
- `Char` is a Unicode scalar value (32-bit) — not a byte.
- `Void` occupies one slot with a unit tag.
- **Value slots are untyped at runtime**: the static type lives in the typed IR and in the type-descriptor table; the runtime tags exist for `Dynamic`, `as` checks, discriminant dispatch, and debugging.

### 4.4 Frames, calls, and closures (D61)

- Each call creates a **frame**: return address, saved frame pointer, local slots, evaluation stack base, drop list, and (for closures) an environment pointer.
- The evaluation stack is a contiguous region per frame; the VM maintains a stack pointer and a frame pointer.
- **Locals** live in fixed slots assigned by the compiler; temporaries live on the evaluation stack. Slots carry the *move flag* described in §7.1.
- **Closures** capture their environment by pointer. If a closure outlives the enclosing scope, the compiler promotes captured variables to heap-allocated cells ("closure promotion"); the runtime provides the cell allocation. The ownership/borrow rules of M0.3 constrain what may be captured (§7.1).
- **Calling convention:** arguments are pushed left-to-right onto the evaluation stack; the callee reads them into its local slots on entry. Return: the callee leaves exactly one value slot for a non-`Void` function, zero for `Void`.
- **Tail calls are not optimized in v1.** A tail-recursive function grows the frame stack; the recursion-depth limit (§7.3) catches runaway recursion with a defined trap instead of a native stack overflow.

### 4.5 Instruction families

| Family | Purpose | Representative operations |
|---|---|---|
| Stack/const | push literals, duplicate, drop | `const`, `dup`, `pop`, `swap` |
| Load/store | read/write local slots and fields | `load_local`, `store_local`, `load_field`, `store_field` |
| Arithmetic | checked integer/float arithmetic | `iadd`, `isub`, `imul`, `idiv`, `imod`, `fadd`, `fsub`, `fmul`, `fdiv` |
| Comparison/branch | comparisons, conditional/unconditional jumps | `ieq`, `flt`, `jump`, `branch_if_false` |
| Aggregate | records, enums, tuples, Option/Result | `new_record`, `new_enum`, `new_tuple`, `enum_discriminant` |
| Collection | list/map/set/array operations | `list_new`, `list_get`, `list_set`, `map_get`, `map_iter_next` |
| Memory | allocation tiers, moves, drops, borrows | `alloc_owned`, `alloc_shared`, `alloc_managed`, `move`, `borrow`, `drop_value` |
| Control | calls, returns, scope exit, unwinding | `call`, `call_indirect`, `return`, `scope_exit`, `unwind` |
| Effect | operations requiring a capability check | `effect_check`, `cap_request`, `cap_verify`, `cap_revoke` |
| Foreign | native calls (always unsafe) | `foreign_call` |
| Sandbox | budget/limit interactions | `fuel_tick`, `deadline_check` |
| Runtime services | clock, randomness, secrets, I/O | `clock_now`, `random_bytes`, `secret_read`, `io_read` |

### 4.6 Module and link model

- Each unit compiles to one `.tbc`. A program is a set of units plus the entry unit.
- **Linking** resolves `bring` edges: the linker checks that every referenced item is `open` (M0.1 §3) and that unit paths match file locations. Visibility violations are link errors (`TDS-T0016` surfaced at link time).
- Import cycles are permitted (M0.1 §3) and resolved by the linker as a fixed point over declarations; a genuinely unresolvable cycle is a reported error, never a silent miscompile.
- The **entry point** is `fn main` in the entry unit (convention fixed in M0.1 §5.2; enforced from M1 onward). A program without an entry point fails at link time with a clear message.

---

## 5. VM behavior

### 5.1 The execution loop

```
loop:
    instruction = fetch(code[pc])
    fuel -= instruction_cost            # sandbox budget (§7.3)
    if fuel <= 0: trap(TDS-S0009)       # budget exhausted
    if deadline passed: trap(TDS-S0009)
    execute instruction                  # may push, pop, call, trap
    pc += 1
```

The loop is a single dispatch loop over a `match` on the opcode (or a computed-goto style table on nightly Rust, behind a feature flag). The VM is **single-threaded** by design (concurrency is not adopted for 1.0 — D74; no concurrency keywords are reserved); any future concurrency proposal must not change the observable semantics of a single-threaded program.

### 5.2 Calls and returns

- `call` pushes a frame, transfers control; `return` pops the frame and restores the caller's stack pointer.
- `give expr` evaluates `expr` and returns it; `give;` returns the unit value.
- A function whose body falls off the end returns the unit value; the type checker (M0.2 §4 and `TDS-T0012`) rejects a fall-off from a non-`Void` function, so the VM never observes it.
- The VM maintains a **frame-depth counter**; exceeding the limit traps (`TDS-R0007`) rather than overflowing the host stack.

### 5.3 Traps and unwinding (D62)

A **trap** is a deterministic runtime error (M0.2 §6.3). The VM's trap policy:

1. A trap **unwinds the current call stack**, running pending destructors (M0.3 §5) in the correct order — owned values are still dropped, `defer` cleanups still run — so resources are not leaked by a crash.
2. The trap is reported with: a stable runtime code (`TDS-R0001…`), a human-readable message, and the source location (file/line/column) when the instruction carries one.
3. The trap then **terminates the program** with a non-zero exit status. TideScript has no exception mechanism, so traps are not catchable in user code (M0.1 §14). The stdlib may provide *checked variants* that return `Result` instead of trapping (e.g. `checked_add`, `get_or_none`) — those are ordinary library functions, not language features.
4. Traps are **never** undefined behavior: the VM must not continue execution after a trap, and the native backend must trap identically (D66).

### 5.4 Lowering of `?` (M0.2 §7.2)

`e?` is not a runtime mechanism; it lowers to a branch plus an early return:

```
value = eval(e)
if value is none:                 # Option case
    return none                  # return the unit's none value
if value is err(x):              # Result case
    return err(x)
value = unwrap(value)
```

The early return runs the scope's cleanup chain (§3.4) exactly like any other exit, so `defer` blocks still run.

### 5.5 Iteration and ordering (D63)

- `for` iterates an integer range; `each` iterates a collection.
- **Iteration order is deterministic and part of the language contract (D63):**
  - `Array`, `List`: ascending index order.
  - `Map`: **insertion order** (a map preserves the order in which keys were first inserted; re-assigning an existing key does not change its position).
  - `Set`: **insertion order**, same rule.
  - `each` over a `Map` yields key/value pairs in that order.
- Alternative considered: hash order (as in many languages) — **rejected** because it is not reproducible across runs or platforms, which would break the determinism goal (D69).
- **Mutation during iteration** (adding/removing elements of the collection being iterated) traps with `TDS-R0006`; mutating *elements* in place is allowed under the normal mutability rules.

### 5.6 Numeric and text semantics (D64)

- Integer arithmetic is **checked** (D26): overflow, division/modulo by zero, and invalid shift widths **trap** (`TDS-R0001`).
- Floating point is **IEEE-754** binary32/binary64 with strict semantics: no reassociation, no fused multiply-add contraction, no fast-math, NaN propagates per IEEE, and `NaN != NaN`. The native backend must match this bit-for-bit (D66).
- `as` conversions follow the M0.2 §6.2 table, including the trapping cases (`TDS-R0002`).
- `Text` is immutable UTF-8; `Char` is a Unicode scalar value. Encoding/decoding errors are traps or `Result`-returning library functions — never silent replacement characters.

### 5.7 Determinism and reproducibility (D63, D64, D58)

For a defined program (no `unsafe`, no foreign code, no concurrency, no ambient clock/randomness):

- results are identical across runs and across backends;
- the bytecode emitted for the same source with the same compiler version and flags is **byte-identical** (no timestamps, no absolute paths in non-debug sections; debug info is a separate, strippable section);
- the runtime does not randomize hash seeds — `Map`/`Set` ordering is insertion order (D63), so no seed-dependent behavior exists.

Programs that *use* clock, randomness, secrets, environment, or foreign code are explicitly outside the deterministic set; the security model marks those effects so a reader can tell.

---

## 6. Runtime responsibilities

The runtime ("`rtlib`") provides everything the bytecode can call into. It is shared by the VM (interpreting) and the native backend (linking).

### 6.1 Memory management duties (D65)

The memory model (M0.3) is enforced **statically** by the checker (M3). The runtime's job is to make the *mechanics* real:

| Runtime duty | Detail |
|---|---|
| Owned allocation | allocation for owned records/enums/collections; freed by the compiler-emitted drop calls |
| Move flags | each local slot carries a "moved" flag; using a moved value traps (`TDS-R0008`) — **debug builds only**; release builds rely on the checker (documented trade-off) |
| Refcounting | `shared` handles increment/decrement a counter; the object is destroyed when the count reaches zero (M0.3 §6) |
| Managed heap | the tracing, non-moving mark-and-sweep collector (M0.3 §7) runs at allocation points and on fuel exhaustion; it is precise about roots (VM stack, globals, live handles) |
| Arena regions | arena push/pop; bulk free without destructors (M0.3 §8) |
| Drop scheduling | destructors and `defer` cleanups run in the order the compiler emits (reverse declaration order; LIFO for `defer`) |
| Secret zeroization | when a `Secret` is dropped, its buffer is zeroized with a platform-provided primitive before release (M0.4 §5) |

**Runtime borrow tracking is deliberately absent.** Aliasing is a static property (M0.3 §3); tracking borrows dynamically would cost performance without adding safety the checker does not already provide. The runtime's `&`/`&mut` values are plain references whose validity is the checker's guarantee.

### 6.2 Capability and effect enforcement (D66)

- Every effectful operation is an instruction that **checks at the point of use** (M0.4 §3.4): policy (static, already proven) → host grant → handle liveness/revocation → constraint check → perform.
- A denied operation traps with `TDS-S0003` (runtime denial) or `TDS-S0010` (constraint violation). Denials never reveal whether a resource exists (D47).
- `cap_revoke` invalidates the authority record; every copy of the handle is dead immediately — the VM checks liveness on each use, so there is no stale-authority window.
- The effect tables shipped in the `.tbc` tell the VM which instructions require a check, so the check cannot be forgotten in the VM's dispatch loop.

### 6.3 Sandbox enforcement (D67)

| Limit | Enforcement point | Outcome |
|---|---|---|
| Fuel (instruction budget) | every instruction decrements a counter (§5.1) | `TDS-S0009` |
| Wall-clock deadline | checked at instruction boundaries and by a host timer | `TDS-S0009` |
| Memory ceiling | managed-heap allocation accounting + arena/stack quotas | `TDS-S0009` (OOM is a defined error, never UB) |
| Recursion depth | frame-depth counter | `TDS-R0007` |
| Path/host constraints | capability checks (§6.2) | `TDS-S0010` |

These are the **VM-side** enforcement points. The native backend must provide equivalent enforcement (M0.4 §9, D51) or the program must run on the VM.

### 6.4 Secret handling duties

- `Secret[T]` values live in a buffer that is zeroized on drop; the compiler/runtime must never copy a secret into a diagnostic, an error message, a log line, or a crash dump (D48).
- `redact(secret)` is the only display path; `reveal(secret)` is the only way to obtain the inner value.
- The runtime's error-reporting path takes a *redaction-aware* value formatter: any value whose type is `Secret[T]` is rendered as a masked form, never as its contents.

### 6.5 FFI boundary duties (D67)

- `foreign fn` calls execute inside a **marshalling shim** that converts TideScript values to the native ABI (explicit lengths; no implicit NUL termination — M0.4 §8.2).
- **Unwinding across the boundary is forbidden.** The shim catches any unwind from native code and converts it into a TideScript trap (`TDS-R0010`).
- Capability handles never cross the boundary; at most an opaque `UInt64` token may be passed, and such a token grants nothing (M0.4 §8.2).
- The native call site is only reachable from an `unsafe` context — a **static** rule (M0.3 §9, `TDS-B0007`), enforced by the checker, not by the VM.

### 6.6 Randomness, clock, and crypto services

- `random_bytes` reads the **OS CSPRNG** directly (`getrandom`, `BCryptGenRandom`, `SecRandomCopyBytes`) — no in-process PRNG fallback (D50).
- The clock service exposes monotonic and wall-clock time; the wall clock is an effect (`clock.now`) and is outside the deterministic set.
- Cryptographic primitives are provided by vetted third-party libraries wrapped in stdlib modules (M0.4 §6) — the runtime exposes the bindings, never a hand-rolled algorithm.

### 6.7 Observability (D68)

The VM exposes, to the embedder and to future tooling:

- instruction/fuel counters and wall-time accounting;
- allocation, GC, and refcount statistics;
- a frame-inspection API (current function, locals, source position) for the future debugger and LSP (M5);
- structured trace events (function entry/exit, effect checks, traps) behind a runtime flag, so tooling never has to re-instrument the VM.

---

## 7. Native compilation architecture (future, M6)

### 7.1 Shared front end

The native backend consumes **the same typed IR** as the VM. The front end is not duplicated; the semantic decisions (typing, moves, effects) are made once, before the split. Any backend-specific difference that would change observable behavior is a **specification bug**, not a backend feature.

### 7.2 Backend choice (D69)

| Option | Assessment |
|---|---|
| **LLVM IR** (brief §7: "investigate LLVM as the initial native backend option") | **Recommended first target.** Mature optimizer and code generator, excellent multi-platform coverage (x86-64, AArch64, …), good debug-info support, and a well-defined IR boundary that matches TideScript's typed IR. Cost: a heavyweight dependency and a longer integration. |
| Cranelift | Lighter and faster to compile; a reasonable fallback if LLVM integration proves impractical in the time budget. Weaker optimization, smaller platform coverage. |
| Hand-written x86-64/AArch64 | Maximum control, no dependency, but a large and risky effort that would consume the M6 budget for little benefit. **Rejected** as a first backend. |

**Decision (D69):** target **LLVM IR** for the first native backend, keep the typed IR backend-neutral so Cranelift or a direct backend remains possible, and **no JIT in the first native milestone** — AOT only. A JIT would add a second code-generation path (and a second set of sandbox obligations) before the language semantics have stabilized.

### 7.3 Native runtime library (`rtlib`)

The native backend links a small runtime library providing the same services the VM calls into: allocator + managed-heap collector, refcount helpers, drop machinery, capability checks, sandbox accounting, secret zeroization, and the FFI marshalling shim. **The `rtlib` API is shared by both paths** — that is what makes parity testable rather than aspirational.

### 7.4 Parity contract (D70)

For every program in the conformance suite, the VM and the native backend must agree on:

| Property | Requirement |
|---|---|
| Program result | identical values (including floating-point bit patterns) |
| Trap behavior | same trap code, same message class, same source location |
| Diagnostics | identical codes and locations for compile-time diagnostics (the front end is shared, so this is automatic) |
| Iteration order | identical (D63) |
| Resource cleanup | identical drop/cleanup order (M0.3 §5) |
| Capability decisions | identical allow/deny outcome and identical denial codes |
| Sandbox outcomes | identical limit-exceeded codes |

Parity is verified by a **differential test suite** (M6): the same program is run on both paths and outputs are compared mechanically. Until that suite exists, the native backend may not claim parity — the honest statement is "unverified".

### 7.5 Sandbox parity and fallback (D71)

- The native executable must run under the **same** sandbox profile as the VM run: capability grant set, policy digest, fuel/deadline/memory limits.
- Where a platform cannot enforce a boundary natively (M0.4 §9.1), the CLI must **refuse to run the program natively** or **fall back to the VM**, and must say which happened. Silently weakening a guarantee is forbidden by the brief (§6C).
- Native code that performs its own I/O (e.g. `foreign fn`) is outside the capability system's view by construction; this is exactly why every `foreign fn` is implicitly unsafe (D49).

### 7.6 Build/deployment

- AOT artifacts are platform-specific and link `rtlib` statically by default; shared-library builds are opt-in.
- Native builds record the compiler version and the typed-IR/binary interface version; a binary built by an incompatible compiler is rejected at load time with a clear message (D58's version rule applies to native artifacts too).
- Reproducible native builds are a goal (the artifact rules of D58 apply to native artifacts too): the same source and flags must produce the same binary bytes on the same toolchain. Absolute paths and timestamps must not leak into the output.

---

## 8. Toolchain and ecosystem architecture

The brief's ecosystem (§8) is planned here so the execution model and the tools grow together.

### 8.1 `tide` CLI (fixed name; subcommand surface is a proposal)

| Subcommand | Purpose | Milestone |
|---|---|---|
| `tide build` | compile units → `.tbc`/`.tprog` (or native artifact) | M5 |
| `tide run` | execute a program (VM by default; `--native` when M6 lands) | M5 |
| `tide check` | parse + type-check only, emit diagnostics; no artifacts | M3/M5 |
| `tide test` | discover and run conformance test files | M5 |
| `tide fmt` | formatter driven by the real grammar | M5 |
| `tide doc` | documentation generator over `///` comments | M5 |
| `tide emit` | dump typed IR / bytecode (debugging and conformance work) | M4/M5 |

### 8.2 `tpm` package manager and `tide.toml`

- `tide.toml` is the manifest: project name, version, entry unit, dependencies (`tpm` packages), target flags, sandbox profile.
- `tpm` resolves dependencies, writes a lockfile with content hashes, and places packages in a local cache. Dependency resolution details are an M5 concern; the **architecture requirement** here is that dependency units compile to the same `.tbc` format and link by the same visibility rules.
- Build cache: content-addressed, keyed by (source hash, compiler version, target flags). Incremental rebuilds recompile only changed units and re-link dependents.

### 8.3 Editor and LSP integration points (M5)

- The grammar, keyword registry, and diagnostic codes are the **single source of truth**: the VS Code extension's syntax highlighting and the LSP server are generated from them, never hand-maintained (brief §8: "Editor support must be connected to the actual language grammar").
- The LSP server needs from the runtime: diagnostics with spans, semantic tokens, hover/type information (from the typed IR), and the frame-inspection API (§6.7) for a future debugger.

### 8.4 Debugger support (M5+)

The VM's frame-inspection API and source-map tables (spans in the `.tbc` debug section) are the contract for a debugger: breakpoints map to instruction offsets, stepping maps to frames, and locals map to slots. The native backend must emit equivalent debug info (LLVM DWARF or the TideScript-native format) for the same features to work there.

---

## 9. Diagnostics catalogs (runtime)

### 9.1 Runtime diagnostics (new in M0.5)

| Code | Condition |
|---|---|
| `TDS-R0001` | arithmetic trap: integer overflow, division/modulo by zero, invalid shift width |
| `TDS-R0002` | out-of-range or invalid checked conversion (`as`) |
| `TDS-R0003` | index out of bounds (array/list/map/tuple) |
| `TDS-R0004` | failed `Dynamic` cast (runtime type mismatch) |
| `TDS-R0005` | failed `UInt32 → Char` conversion (not a Unicode scalar value) |
| `TDS-R0006` | collection mutated during iteration |
| `TDS-R0007` | recursion/frame-depth limit exceeded |
| `TDS-R0008` | use of a moved value detected at runtime (debug builds only) |
| `TDS-R0009` | shared/managed handle dereferenced after its target was released |
| `TDS-R0010` | foreign call attempted to unwind across the FFI boundary |
| `TDS-R0011` | artifact integrity failure (content hash mismatch) or incompatible artifact version |
| `TDS-R0012` | runtime service error (host I/O failure, secret store unavailable, crypto backend failure) |

### 9.2 Cross-references

| Family | Defined in | Meaning |
|---|---|---|
| `TDS-T0001…T0016` | [`TYPE_SYSTEM.md`](TYPE_SYSTEM.md) §10 | compile-time type diagnostics |
| `TDS-B0001…B0010` | [`MEMORY_MODEL.md`](MEMORY_MODEL.md) §11 | ownership/borrow diagnostics (B0010 is a runtime class) |
| `TDS-S0001…S0010` | [`SECURITY_MODEL.md`](SECURITY_MODEL.md) §10 | security/effect/sandbox diagnostics (S0003/S0009/S0010 fire at runtime) |
| `TDS-R0001…R0012` | this document §9.1 | runtime traps and runtime-service errors |

Code families never overlap, and each code is stable once assigned: a code's meaning may gain wording, but its *condition* never changes meaning silently. The M0.6 review verifies this table mechanically.

---

## 10. Decision log (M0.5 additions — continues D1–D53)

| # | Decision | Rationale | Status |
|---|---|---|---|
| D54 | The two execution paths share the entire front end and the typed IR; they diverge only after it | brief §7 fixes both pipelines; one semantic source of truth prevents drift | RESOLVED-M0.5 |
| D55 | The typed IR carries types, explicit conversions, effect sets, and ownership/move facts; `when`/`?`/`each`/`defer` are lowered before the split | the IR is the contract both backends implement; lowering removes source-level structure from the backend problem | RESOLVED-M0.5 |
| D56 | Generics are **monomorphized** per instantiation; `Dynamic` is the only uniform (boxed) type | no boxing for ordinary code; keeps the memory tiers meaningful; M0.2 §8's checking results are unaffected | RESOLVED-M0.5 |
| D57 | The VM is a **stack machine** with explicit frames | simplest correct Rust implementation; clear trap/frame bookkeeping; a register machine would change the artifact format | RESOLVED-M0.5 |
| D58 | Bytecode container `.tbc` (magic, version, section table, content hash, strippable debug section); program bundle `.tprog`; versions are checked and mismatches rejected | artifact integrity and honest failure; debug info separable for reproducible builds | RESOLVED-M0.5 |
| D59 | Fixed-size instruction records: 1-byte opcode + operand payload; relative branch targets; little-endian, platform-independent | position-independent code; stable encoding; the final opcode table is fixed in M4 with tests | RESOLVED-M0.5 |
| D60 | Uniform 16-byte value slot: 1-byte tag + 8-byte payload + padding; small scalars inline, aggregates heap-referenced | one representation for both backends; no boxing of arithmetic results | RESOLVED-M0.5 |
| D61 | Frames carry locals, evaluation stack base, drop list, and closure environment; closures capture by environment pointer with compiler promotion when needed | closure semantics must be identical in both backends; capture rules stay constrained by M0.3 | RESOLVED-M0.5 |
| D62 | Traps unwind deterministically, run pending destructors and `defer` cleanups, report a stable code + source location, and terminate the program; traps are not catchable in user code | TideScript has no exception mechanism (M0.1 §14); checked stdlib variants are the alternative | RESOLVED-M0.5 |
| D63 | Collection iteration order is deterministic: arrays/lists by index, maps/sets by **insertion order** | reproducibility across runs, platforms, and backends; hash order rejected | RESOLVED-M0.5 |
| D64 | Strict IEEE-754 floating point (no fast-math, no contraction), checked integer arithmetic, immutable UTF-8 `Text`, Unicode-scalar `Char` | backend parity requires bit-identical numeric results | RESOLVED-M0.5 |
| D65 | Ownership is enforced statically; the runtime keeps move flags in debug builds only and implements refcounts, the managed heap, arenas, drops, and secret zeroization | defense in depth where cheap; no dynamic borrow tracking | RESOLVED-M0.5 |
| D66 | Capability checks happen at the point of use inside effect-performing instructions, guided by the artifact's effect tables | a check cannot be forgotten in the dispatch loop; revocation is immediate | RESOLVED-M0.5 |
| D67 | Sandbox limits (fuel, deadline, memory ceiling, frame depth) are enforced by the VM at defined points and reported as `TDS-S0009`/`TDS-R0007` | runaway programs must fail in a defined way, never by crashing the host | RESOLVED-M0.5 |
| D68 | The runtime exposes counters, statistics, frame inspection, and trace events for future debugger/LSP tooling | tooling must not require re-instrumenting the VM | RESOLVED-M0.5 |
| D69 | Native backend targets **LLVM IR** first (per brief §7), keeps the typed IR backend-neutral, and ships **AOT only** (no JIT initially) | brief's LLVM investigation; a JIT doubles the code-generation and sandbox surface too early | RESOLVED-M0.5 |
| D70 | A **parity contract** lists exactly what VM and native must agree on; parity is claimed only after a differential suite passes | makes parity testable instead of aspirational (brief §7) | RESOLVED-M0.5 |
| D71 | Native runs under the same sandbox profile; where a platform cannot enforce a boundary natively, the CLI refuses or falls back to the VM and says so | brief §6C requires honest platform limitations | RESOLVED-M0.5 |

---

## 11. What this document does NOT specify (honest boundaries)

- **The final opcode table and its numeric encodings** — fixed in **M4** together with the VM and its tests (D59 fixes the encoding rules only).
- **The exact `.tbc` binary layout byte-for-byte** — M4; M0.5 fixes the sections, versioning, and integrity rules.
- **Instruction cost model and fuel accounting granularity** — M4.
- **The managed-heap collector implementation** (data structures, pause behavior) — M4; the *strategy* (tracing, non-moving, mark-and-sweep, precise roots) is fixed in M0.3 §7.
- **`rtlib`'s API shape** — M4/M6; the responsibilities are fixed in §6.
- **The native linker, object format, and platform matrix** — M6.
- **Package resolution and version semantics for `tpm`** — M5.
- **Debugger wire formats and the LSP protocol details** — M5; the runtime hooks are fixed in §6.7.
- **Concurrency** — not adopted for 1.0 (D74). The VM is single-threaded; no parallel execution, no data-race story, and no `Send`/`Sync`-style properties are specified or claimed. A future revision that adds concurrency must preserve the semantics of single-threaded programs and the sandbox model.
- **`match` / pattern matching runtime representation** — `match` is a reserved keyword with no production and is not adopted for 1.0 (D84); pattern matching is a compile-time construct, so this document reserves the question rather than answering it.
- **Any enforcement.** No compiler, VM, runtime, native backend, or executed program exists. Every statement in this document is a design contract for M1–M6.
