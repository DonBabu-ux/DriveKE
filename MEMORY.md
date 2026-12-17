# Durable Project Memory

## DRIVE KE — The East African Driving Experience

The user provided a comprehensive production brief for a Unity/Android 3D mobile driving simulator called **DRIVE KE** and explicitly asked: **"Save this in memory."**

- Authoritative brief: [DRIVEKE/PROJECT_BRIEF.md](DRIVEKE/PROJECT_BRIEF.md)
- Project memory instructions: [AGENTS.md](AGENTS.md)

Treat the authoritative brief as the source of truth for all future DRIVE KE work. The user's brief ended at section 21 (USER INTERFACE AND UX); if they provide a continuation, append it to the authoritative brief rather than replacing earlier requirements.

Status: specification saved. The user later appended the MASTER VISUAL ASSET PRODUCTION PROMPT, which was appended to the authoritative brief. A user-supplied image named `1000470351.png` could not be read because the current model does not support image input; the user was informed. No game implementation or asset generation has been started yet.

## MYLIFEOS (M.Y.O.S.) — Premium Offline-First Personal Life Operating System

The user provided a comprehensive master development prompt for an Android app called **MyLifeOS (M.Y.O.S.)** and explicitly asked: **"Save this to memory MASTER DEVELOPMENT PROMPT — MYLIFEOS (M.Y.O.S.)"**.

- Authoritative brief: [MYLIFEOS/PROJECT_BRIEF.md](MYLIFEOS/PROJECT_BRIEF.md)
- Project memory instructions: [AGENTS.md](AGENTS.md)

Treat the authoritative brief as the source of truth for all future MyLifeOS work. The brief covers sections 1–26, required screens 1–40, and ends with the final non-negotiable requirement. If the user provides a continuation, append it to the authoritative brief rather than replacing earlier requirements.

Status: full specification saved, including the final continuation with sections 15–16 and the final instruction. The user authorized implementation and requested repository/Android inspection first. No MyLifeOS implementation has been started yet.

## NEXORA — Intelligent Network Platform

The user provided a master project prompt for a commercial intelligent network platform called **NEXORA** and asked to **"save to memory"**.

- Authoritative brief: [NEXORA/PROJECT_BRIEF.md](NEXORA/PROJECT_BRIEF.md)
- Project memory instructions: [AGENTS.md](AGENTS.md)

Treat the authoritative brief as the source of truth for all future NEXORA work. The full spec (sections 1–19) is now saved. Section 9 was initially received truncated; the user supplied the continuation which completes section 9 and adds sections 10–19 (PART 2/3 continuation, including the "How to use it" note and the "First Task" blueprint requirement). The original truncated stub was kept for traceability and the continuation was appended.

Status: specification complete (sections 1–19). No NEXORA implementation has been started yet. The spec mandates that the first response/task be a comprehensive technical blueprint (no code first).

## TIDESCRIPT — General-Purpose Programming Language (formerly HOLLIS)

The user provided a master project initialization prompt for a programming language originally named **Hollis** and asked that it be treated as the authoritative spec. On 2026-12-12 the project was officially renamed **TideScript (TDS)** — a naming migration only, explicitly not a redesign.

- Authoritative brief: [TIDESCRIPT/PROJECT_BRIEF.md](TIDESCRIPT/PROJECT_BRIEF.md) (verbatim original prompt + appended rename continuation)
- Project memory instructions: [AGENTS.md](AGENTS.md)

Official naming: language TideScript, abbreviation TDS, source extension `.tds`, compiler CLI `tide`, package manager `tpm`, manifest `tide.toml`. `.tdx` is reserved and unused.

Status: **M0 (specification) COMPLETE as design and APPROVED by the user (2026-12-13)** — M0.1 grammar, M0.2 types, M0.3 memory, M0.4 security, M0.5 execution, M0.6 review/consolidation all finished; the M0.6 approval is recorded in `TIDESCRIPT/PROJECT_BRIEF.md` and authorized M1. Consolidated spec: `specification/LANGUAGE_SPEC.md`; detail: `specification/GRAMMAR.ebnf` (~100 productions) + `specification/SYNTAX.md` (42 active + 5 reserved keywords, precedence table, decisions D1–D85, open questions U1–U21 — only U19 opcode table/`.tbc` layout, U20 `rtlib` API, U21 tail-call policy remain open, for M4/M6) + `specification/TYPE_SYSTEM.md` (types, inference, checked arithmetic, conversions, Option/Result, diagnostics TDS-T0001…16) + `specification/MEMORY_MODEL.md` (allocation tiers, moves, borrows, lifetimes, refcount + tracing GC, arenas, unsafe, `defer`, diagnostics TDS-B0001…10) + `specification/SECURITY_MODEL.md` (policy-vs-grant, capabilities, effect system, secrets, crypto rules, FFI, sandboxing, diagnostics TDS-S0001…10) + `specification/EXECUTION_MODEL.md` (pipeline, typed IR, bytecode container/instruction families, VM behavior, runtime duties, LLVM-IR native backend AOT-only, VM↔native parity contract, diagnostics TDS-R0001…12) + `specification/TOOLCHAIN.md` (M1: `tide` CLI + `tide.toml` manifest) + `specification/COMPILER_READINESS.md`. The M0.6 review fixed **3 documentation-example defects** (found by the new `tests/spec/check_doc_examples.py`) and **10 cross-document contradictions** (D72–D85 close U6, U8, U9, U11–U18; notably `match`/pattern matching deferred for 1.0 per D84, concurrency keywords deliberately not reserved per D74, no collection literals per D82, ASCII identifiers per D80). Design-verification suites executed 2026-12-13: prototype regression 15/15, conformance corpus 43/43 (17 valid + 26 invalid), spec consistency checker all checks passed (with negative control), doc-example checker all examples behave as documented — parse-level and document-level only.

Status update (2026-12-14): **M2 (Rust parser + AST) COMPLETE — implemented and tested**, and **Batch 2 / M3 foundation COMPLETE — implemented and tested**. The Rust workspace at `TIDESCRIPT/compiler/` now contains `tds-lexer`, `tds-ast`, `tds-parser`, `tds-sema` and `tds-cli`. `tds-sema` performs name resolution, scope/duplicate/predeclared checks, nominal type resolution, literal adaptation and range checks, no-implicit-conversion checks, operator/cast/propagation/member/index rules, call arity/labels/types, `give`/return checking, and graceful `Unknown` degradation for deferred generics, cross-unit imports, capabilities/effects and unspecified stdlib APIs. Decision **D87** added `TDS-T0017` (unknown value identifier) and is implemented; **U22** remains open (whole-unit item lookup is an implementation assumption). `tide check` now runs lex → parse → semantic analysis with `TDS-L`, `TDS-P` and `TDS-T` diagnostics; `emit tokens` and `emit ast` remain, and `build`/`run`/`test`/`fmt`/`doc` still refuse. Tests: **107/107 Rust tests pass**, including 32 exact-code semantic analyzer tests; spec consistency passes with D1–D87, U1–U22, 65 diagnostic codes and 42+5 keywords. Reports: `TIDESCRIPT/REPORTS/M2-PARSER-AST-REPORT.md` and `TIDESCRIPT/REPORTS/BATCH2-SEMANTIC-ANALYSIS-REPORT.md`. Still not implemented: full type system, borrow/capability/effect checking, bytecode, VM, runtime, native backend, `tpm`, formatter, doc generator and LSP — no TideScript program has ever been executed.

Status: **M1 (compiler foundation) COMPLETE — implemented and tested (2026-12-13)** — the first milestone with real code. Rust workspace at `TIDESCRIPT/compiler/` (workspace crates `tds-lexer` and `tds-cli`, binary `tide`; **no external dependencies**, `std` only; built and verified with Rust 1.100.1 on aarch64). Implemented: the **lexer** implementing `specification/SYNTAX.md` §8 exactly (ASCII identifiers per D80, frozen 42 active + 5 reserved keyword registry, decimal/hex/binary/octal/float literals with `_` separators and no type suffixes, text/char literals with the full escape set, `//`/`///`/nested-block comments, maximal-munch operators and punctuation, byte-accurate spans, new `TDS-L0001`…`TDS-L0009` diagnostic family), `.tds` source discovery, the `tide.toml` manifest reader, and the D85-fixed `tide` CLI surface (`check` does a lexical check, `emit tokens` prints the token stream; `build`/`run`/`test`/`fmt`/`doc` exist in the surface but refuse to run with exit code 2 and name their milestone). Tests: **51/51 Rust tests pass** (19 lexer unit + 14 lexer conformance + 8 CLI unit + 10 CLI end-to-end); the four design suites still pass. The tests found and fixed **6 real defects** (missing `:` token, line comments emitted as doc tokens, `_` separators dropped from token text, broken `\u{…}` decoding, cascading char-literal errors, and `0..9` mis-lexed as a malformed float). **Still not implemented: parser, AST, type/borrow/capability/effect checking, bytecode, VM, runtime, native backend, `tpm`, formatter, doc generator, LSP — no TideScript program has ever been executed.** M2 (Rust parser + AST) is next; the Python prototype is retired there.
