# TIDESCRIPT — Security Model Specification (M0.4)

| | |
|---|---|
| **Status** | APPROVED (design) — nothing here is implemented, enforced, or sandboxed |
| **Milestone** | M0.4 — Security model (brief §10, §6) |
| **Depends on** | [`SYNTAX.md`](SYNTAX.md), [`TYPE_SYSTEM.md`](TYPE_SYSTEM.md), [`MEMORY_MODEL.md`](MEMORY_MODEL.md) |
| **Version** | 0.4.0-m0.4 (2026-12-13) |

This document defines TideScript's three-layer security architecture: language-level safety, capability-based permissions with an effect system, and runtime isolation — plus secret handling, secure randomness, cryptographic integration rules, authentication/authorization interfaces, and FFI boundaries.

**Standing honesty note (brief §6):** *no security guarantee is claimed here.* No capability checker, effect checker, sandbox, or audit mechanism exists. Every rule below is a contract for M3/M4/M5. Until they are implemented, a TideScript program has **no** runtime protection — the language does not yet prevent misuse, and this document says so rather than implying otherwise.

---

## 1. Threat model and principles

**Defended against (once implemented):** accidental overreach by well-intentioned code; accidental disclosure of secrets; privilege escalation across declared boundaries; unbounded resource consumption in sandboxed execution; tampering with code outside a capability's scope.

**Explicitly not defended against (honest limits):** malicious code running with full authority (the owner of a process can always do anything the OS permits it to do); side-channel attacks (timing, speculative execution); vulnerabilities in the VM implementation itself; attacks on the host OS; code that has been granted a capability (it may misuse it). Safety in TideScript is **scope-limited by design**: a capability is exactly as powerful as the grant behind it, and no grant is implicit.

**Principles:**

1. **Deny by default.** No effectful operation succeeds without an explicit grant; absence of a policy means denial.
2. **Declaration ≠ grant.** A `security` block states *what the code needs*; only the host grants *what it may do*. The effective permission set is `grant ∩ policy` — a program can never widen its own authority (D43).
3. **Verify at the point of use.** Capabilities are re-checked when exercised, not only when acquired, so revocation takes effect immediately (D46).
4. **Least privilege by construction.** Capabilities are scoped to resources (paths, hosts, ports), not blanket "filesystem/network access".
5. **Effects make the invisible visible.** Security-sensitive operations are statically visible as *effects*, so a reader can audit a unit's power without reading the whole call graph.
6. **No invented cryptography.** Established, vetted implementations only (D50).

## 2. Layer A — language-level safety

Ownership, moves, borrows, lifetimes, checked arithmetic, and checked conversions are specified in [`MEMORY_MODEL.md`](MEMORY_MODEL.md) and [`TYPE_SYSTEM.md`](TYPE_SYSTEM.md). Those rules are what prevent use-after-free, double-free, dangling references, unchecked access, and buffer overflows **in safe code**.

**Status: designed, not enforced.** No borrow checker, no runtime bounds model, no VM exists. Additionally, the following remain open and are **not** claimed:

- **Data races:** concurrency is undesigned (U8), so race-freedom is limited to single-threaded aliasing rules. Until U8 is resolved, TideScript makes no multi-threaded safety claim.
- **Unsafe code:** `unsafe` blocks explicitly suspend the guarantees (§9 of MEMORY_MODEL.md); the safety of a program is conditional on its unsafe regions being correct.

## 3. Layer B — capability-based permissions

### 3.1 Permission declarations (policy, not grant)

```tds
security application do
    default deny;
    allow filesystem.read path "./data/";
    allow network.connect host "api.example.com" port 443;
    deny filesystem.write path "/";
end
```

Semantics (D43):

- A `security` block is a **policy declaration** describing the capabilities the unit *declares it needs*. It grants nothing by itself and never touches the OS.
- The policy is **deny-by-default**: only explicitly allowed capabilities are permitted; `default allow` (grammatical) inverts the *policy* side only — the host grant still bounds the result.
- The **effective permission set** for a running unit is:

  ```
  effective = host_grant ∩ unit_policy
  ```

  The host grant is supplied by the embedder (CLI flags, a manifest, or an embedding application); the unit cannot widen it. If the host grants nothing, effective permissions are empty — the unit runs but every effectful operation fails closed.
- Constraints are part of the permission: `path "./data/"` means *only* paths under that root; `host`/`port` restrict the network target. Constraint checks are **runtime** checks because paths and hosts are dynamic values.
- `deny` clauses subtract from the policy (explicit deny beats allow).

### 3.2 Capability kinds and handles

A **capability kind** names a class of protected operation:

| Kind | Scope granted | Typical effect |
|---|---|---|
| `filesystem.read` | read files under a path root | `filesystem.read` |
| `filesystem.write` | write files under a path root | `filesystem.write` |
| `network.connect` | outbound connections to host:port | `network.connect` |
| `network.listen` | bind a local port | `network.listen` |
| `clock.now` | read the wall/monotonic clock | `clock.now` |
| `random.bytes` | cryptographic randomness | `random.bytes` |
| `secret.read` | read named secrets from the host secret store | `secret.read` |
| `env.read` | read named environment variables | `env.read` |
| `process.spawn` | start child processes | `process.spawn` |
| `ffi.call` | call foreign (native) functions | `ffi.call` |

A **capability handle** is a runtime value of type `Capability[K]` (predeclared generic type; `K` is a capability-kind marker type such as `FilesystemRead`). Handles are Copy (they are references to host-side authority) and can be passed, stored, delegated, and revoked.

Runtime API (predeclared functions — identifiers, not keywords):

| Call | Meaning |
|---|---|
| `request(K, constraints…)` | ask the host for a capability; returns `Capability[K]` or fails closed |
| `verify(cap, action)` | `Bool` — whether the handle currently authorizes `action` |
| `revoke(cap)` | revoke the handle (and any delegated copies) |
| `cap.is_valid()` | `Bool` — whether the handle is still live |

### 3.3 Delegation and revocation

- **Delegation:** passing a handle to another function delegates that exact authority — no more, no less. A delegated handle cannot exceed its parent's constraints (a delegated handle is a *narrowing* of the original).
- **Revocation:** `revoke` invalidates the handle **and every copy of it** (handles share one authority record). Subsequent use — including use through a delegated copy — fails immediately (D46). There is no "use-after-revoke" window because checks happen at the point of use, not at acquisition.
- **No escalation:** a program cannot construct a handle that its own policy does not allow; `request` consults `effective = grant ∩ policy`.

### 3.4 Runtime verification

Every effectful operation performs, in order: (1) policy check (static — already passed at compile time), (2) host-grant check, (3) handle liveness/revocation check, (4) constraint check (path/host/port), (5) the operation itself. Failure at any step is a **security denial** (`TDS-S0003`), reported without leaking whether the path existed (no existence oracle — D47).

## 4. Effect system

### 4.1 What effects are

An **effect** names a security-relevant operation class. Every effectful builtin, prelude function, and foreign function carries exactly one effect tag (or a set). Effects are *not* values; they are static properties of operations, used for checking and auditing.

### 4.2 Declaration syntax (RESOLVED-M0.4)

```tds
fn read_config(path: Text) -> Text effect filesystem.read do
    give filesystem.read_text(path);
end

fn fetch(url: Text) -> Text effect network.connect do
    give network.get(url);
end
```

- `effect` lists the effects a function **requires**. The list is placed after the optional return type and before `do`.
- **Inference:** a function's effect set is the union of the effects of the operations it calls. The declared list is an **assertion**; if the inferred set is not a subset of the declared list, the declaration is incomplete → `TDS-S0002`.
- A function with no declared effects may still call effectful operations — the checker rejects that (`TDS-S0002`), which is what makes the audit meaningful.
- **Higher-order functions:** effect sets propagate through function values (`fn` literals and `fn`-typed parameters). Passing an effectful function into a parameter propagates the caller's requirement, so effects cannot be laundered through indirection.

### 4.3 Checking rules

1. A call to an effectful operation is permitted **statically** only if the effect is allowed by the enclosing **unit policy** (`security` block). Otherwise `TDS-S0001` (compile-time).
2. At **runtime**, the operation must additionally be covered by the host grant and any handle's constraints (`TDS-S0003`).
3. A function's declared effects must cover its inferred effects (compile-time, `TDS-S0002`).
4. Effects of a whole unit = union over its items; the unit's policy must permit them all.

**Audit property:** the set of effects a unit may perform is readable from its `security` block plus the declared effect lists — a small, reviewable surface.

## 5. Secrets

- The predeclared type `Secret[T]` wraps a sensitive value.
- **Access:** `reveal(secret)` returns the inner value; it is the only way out. `redact(secret)` returns a masked display form (`"••••••"` plus a length class).
- **No implicit conversion:** `Secret[Text]` cannot be `as Text`; conversion requires `reveal`. Secrets cannot be interpolated into text, printed, or compared for content.
- **Diagnostics hygiene (D48):** compiler diagnostics, runtime error messages, and crash reports must never contain secret *values* — only their type and, where safe, a redacted form. This is a compiler obligation, enforceable at M3/M5.
- **Erasure:** when a `Secret` is dropped, its buffer is **zeroized** before release. The zeroization routine must be the platform-provided one where available (e.g. `explicit_bzero`), never a hand-rolled loop that a compiler might optimize away — the compiler must not elide zeroization.
- Secrets are obtained from the host's secret store (`secret.read` effect); TideScript core ships **no** hard-coded secrets and no secret storage of its own.

## 6. Secure randomness and cryptography (D50)

- **Randomness:** `random.bytes(n)` returns `Array[UInt8]` from the **operating system's CSPRNG** (`getrandom`/`/dev/urandom` on Linux, `BCryptGenRandom` on Windows, `SecRandomCopyBytes` on macOS). TideScript **never** ships a home-made PRNG. The VM exposes the OS source directly; the native backend calls the same OS API.
- **Cryptography:** no cryptographic algorithm is defined in TideScript. Crypto is provided by **vetted third-party implementations** exposed through the standard library — concretely, the RustCrypto family (`sha2`, `sha3`, `blake3`, `chacha20poly1305`, `x25519`, `ed25519`, `argon2`, `hmac`, `hkdf`, `aes-gcm`, `p256`) wrapped by TideScript stdlib modules. The stdlib must expose only high-level, misuse-resistant APIs (e.g. AEAD encrypt/decrypt, password hashing with a configured cost, signature sign/verify) — not raw cipher primitives with caller-chosen modes.
- **Rules:** no custom algorithms; no "random" fallback to a non-cryptographic source; constant-time primitives from the vetted libraries; no home-grown key derivation; algorithm agility is the library's, not the language's.
- **Key handling:** keys are `Secret[Array[UInt8]]` values, zeroized on drop (§5).

## 7. Authentication and authorization interfaces

- TideScript core defines **no** authentication scheme, credential format, or authorization policy language. It defines the *interfaces* a host or library provides:

| Interface | Responsibility |
|---|---|
| `Authenticator` | verify an identity claim (e.g. token, certificate) and return a principal identity |
| `Authorizer` | decide whether a principal may perform an action within a resource scope |
| `CredentialStore` | hold and rotate secrets/credentials on behalf of the host |

- These are library-provided traits (the `trait` keyword is reserved for M0.2/M0.6); the spec fixes the *responsibility split*, not the syntax, because it depends on the trait work.
- **Authoritative source of identity is the host.** A TideScript program may hold a principal value but can never mint one: only an `Authenticator` supplied by the host or an authenticated library may produce one.

## 8. FFI security

### 8.1 Declaration syntax (RESOLVED-M0.4)

```tds
foreign fn c_puts(text: Text) -> Int32 from "libc";
foreign fn memset(buf: RawPtr[UInt8], value: Int32, count: Int64) -> RawPtr[UInt8] from "libc";
```

- `foreign fn` declares an external native function **without a body**; `from "…"` names the native library to link (optional; defaults to the process's default link set).
- **Every `foreign fn` is implicitly `unsafe`**: calling one requires an unsafe context (`TDS-B0007`). There is no safe FFI — this is deliberate (D49): any native call can violate memory safety, so the boundary is explicit.
- `foreign` declarations are **unit-level only** (not inside records) and may not be generic in M0.4.
- Foreign functions carry the effect `ffi.call`; calling one therefore requires `ffi.call` in the function's declared effects and in the unit's policy.

### 8.2 ABI and safety rules

- Signatures use TideScript types only; `RawPtr[T]` is the only way to express raw memory. `Text` is passed as UTF-8 bytes **plus an explicit length** where the ABI requires it — TideScript does **not** assume NUL termination, and a `Text` argument is never implicitly NUL-terminated in memory.
- The caller is responsible for buffer sizes; the VM does not validate native writes (impossible) — hence `unsafe`.
- Foreign functions must not be used to smuggle capabilities: a capability handle cannot be passed to native code except as an opaque `UInt64` token, and such tokens are not capabilities.
- **Panics/unwinding across the boundary are forbidden:** a foreign call that unwinds is caught at the boundary and converted into a TideScript error (implementation detail for M4/M5; the *rule* is fixed here).

## 9. Layer C — runtime isolation (sandboxing)

The VM executes each unit under a sandbox composed of the host grant and the runtime limits:

| Boundary | Enforcement | Notes |
|---|---|---|
| Filesystem | path confinement to granted roots; symlink resolution **before** the check | no path traversal, no symlink escape |
| Network | host/port allowlist; DNS resolution results re-checked against the allowlist | prevents DNS rebinding to an ungranted IP |
| Memory | heap ceiling for managed tier; arena and stack quotas | OOM is a deterministic sandbox error, not UB |
| Execution | instruction/fuel budget; wall-clock timeout; recursion depth limit | runaway loops are stopped |
| Capabilities | every effectful op re-checked (§3.4) | revocation is immediate |
| Processes | child processes only with `process.spawn`; no shell by default | argument-vector exec, no string interpolation into a shell |

**VM vs native parity.** Native compilation must preserve these guarantees *or* document, per platform, what it cannot preserve (D51). Where a platform cannot enforce a boundary natively, the honest fallback is: **untrusted code runs on the VM**. The CLI must make that choice explicit rather than silently weakening guarantees.

### 9.1 Platform limitations (documented honestly)

| Boundary | Linux | Windows | macOS | Notes |
|---|---|---|---|---|
| Filesystem confinement | yes (namespaces/bind-mount + `openat` confinement) | partial (no true jail; path checks + restricted token) | partial (sandbox profiles; path checks) | Windows/macOS rely on path validation, which is weaker against exotic races |
| Network allowlist | yes (egress firewall rules / network namespace) | possible (firewall rules per process) | possible (sandbox profile + pf rules) | raw sockets need explicit handling |
| Memory ceiling | yes (rlimit/cgroup) | yes (job objects) | yes (rlimit) | native code must cooperate with `mmap`/`VirtualAlloc` limits |
| Execution budget | yes (signals + fuel counter) | yes (job objects) | yes (signals) | wall-clock timers are best-effort under heavy load |
| Process isolation | yes | partial | partial | "process isolation where supported" per brief §6C |

Exact enforcement mechanisms are **M0.5/runtime** decisions; the table records the *known* platform reality rather than promising uniformity.

## 10. Diagnostics catalog (contract for M3/M5)

| Code | Condition |
|---|---|
| `TDS-S0001` | effect not permitted by the unit policy (compile-time) |
| `TDS-S0002` | declared effect list missing/contradicting the inferred effects |
| `TDS-S0003` | operation denied at runtime (grant missing, revoked, or constraint violated) |
| `TDS-S0004` | capability request refused (kind not granted) |
| `TDS-S0005` | capability handle used after revocation |
| `TDS-S0006` | delegated capability exceeds the parent's constraints |
| `TDS-S0007` | foreign function called outside an unsafe context (also `TDS-B0007`) |
| `TDS-S0008` | secret value leaked into a diagnostic/log path (compiler/runtime obligation) |
| `TDS-S0009` | sandbox limit exceeded (memory, fuel, depth, timeout) |
| `TDS-S0010` | policy violated at runtime (e.g. path outside granted root) |

## 11. Decision log (M0.4 additions — continues D1–D42)

| # | Decision | Rationale | Status |
|---|---|---|---|
| D43 | `effective = host_grant ∩ unit_policy`; declarations grant nothing; policy is deny-by-default | brief §6B: a declaration must never be confused with an OS grant | RESOLVED-M0.4 |
| D44 | Capabilities are runtime values of type `Capability[K]`, Copy handles over shared authority records | enables passing/delegation/revocation without inventing a new ownership model | RESOLVED-M0.4 |
| D45 | Capability kinds are a fixed taxonomy (filesystem/network/clock/random/secret/env/process/ffi) | a closed set is auditable; open-ended strings are not | RESOLVED-M0.4 |
| D46 | Capabilities are verified **at the point of use**; revocation invalidates all copies immediately | no stale-authority window | RESOLVED-M0.4 |
| D47 | Denials must not reveal resource existence (no existence oracle) | avoid turning denials into an information leak | RESOLVED-M0.4 |
| D48 | Secrets: `Secret[T]`, explicit `reveal`, zeroization on drop, never in diagnostics | least surprise + hygiene | RESOLVED-M0.4 |
| D49 | All `foreign fn` declarations are implicitly unsafe; unit-level only; effect `ffi.call` | no safe FFI; explicit boundary | RESOLVED-M0.4 |
| D50 | Randomness from the OS CSPRNG only; cryptography exclusively via vetted libraries (RustCrypto) wrapped by stdlib | brief §6: never invent custom cryptographic algorithms | RESOLVED-M0.4 |
| D51 | Native backend must preserve sandbox guarantees or document the gap per platform; untrusted code falls back to the VM | brief §6C honesty requirement | RESOLVED-M0.4 |
| D52 | Effect system: inferred effect sets + explicit `effect` declaration lists; policy checked statically, grant checked at runtime | makes security-relevant operations auditable (brief §6 additional requirements) | RESOLVED-M0.4 |
| D53 | Authentication/authorization are host/library responsibilities; the language defines interfaces only | no built-in identity system in a systems language | RESOLVED-M0.4 |

## 12. Syntax surface added by M0.4

| Construct | Form | Status |
|---|---|---|
| Effect declaration | `fn f(…) -> T effect filesystem.read do … end` | new keyword `effect` |
| Foreign declaration | `foreign fn c_puts(text: Text) -> Int32 from "libc";` | new keywords `foreign`, `from` |

The `security` block syntax (M0.1) is unchanged; M0.4 fixes its **meaning** (policy, not grant). Keyword registry: **42 active** (`effect`, `foreign`, `from` added; `effect` leaves the reserved list), **5 reserved** (`match`, `trait`, `impl`, `self`, `capability`).

## 13. What this document does NOT specify (honest boundaries)

- **Bytecode/VM mechanics** of capability checks, fuel metering, sandbox setup, secret zeroization in the runtime — **M0.5**.
- **The effect system's interaction with concurrency** (suspend/resume, effect polymorphism) — blocked on U8.
- **Trait syntax** for the `Authenticator`/`Authorizer` interfaces — reserved; not adopted for 1.0, so these are library-level concepts described by their responsibilities rather than by language syntax.
- **Policy language for `security` blocks** beyond the current literal constraints (e.g. wildcards, ranges, time-bounded grants) — **resolved for 1.0 by D78**: constraints stay literal-only (`path "…"`, `host "…"`, `port N`, `amount N`); richer forms need a policy grammar and are deferred.
- **Any enforcement.** No capability checker, effect checker, sandbox, secret store, or crypto binding exists. §10 is a contract, not a feature, and no program has ever been run under any of these rules.
