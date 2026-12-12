# TideScript — Roadmap

| | |
|---|---|
| **Last updated** | 2026-12-12 |
| **Overall status** | M0 (specification) in progress — M0.1 complete |
| **Hard gate** | No compiler implementation starts before M0.6 review approval |

Status vocabulary (from `PROJECT_BRIEF.md` §11): PROPOSED → APPROVED → IMPLEMENTED → TESTED → VERIFIED. A milestone is **COMPLETE (design)** when its specification documents are finished and cross-checked; it is **IMPLEMENTED** only when real code exists with tests.

---

## M0 — Language specification (current phase)

| # | Milestone | Status | Deliverables |
|---|---|---|---|
| M0.1 | Grammar & syntax | **COMPLETE (design)** 2026-12-12 | `specification/GRAMMAR.ebnf`, `specification/SYNTAX.md`, keyword registry (33 active + 8 reserved), precedence table, decision log D1–D19, open questions U1–U11, 6 verified examples, 7 negative grammar tests, validation harness 13/13 |
| M0.2 | Type system | NOT STARTED | `specification/TYPE_SYSTEM.md`: primitive types, inference rules, generics, type checking, conversions, Option/Result, diagnostics taxonomy |
| M0.3 | Memory model | NOT STARTED | `specification/MEMORY_MODEL.md`: ownership, borrowing, lifetimes, managed memory + GC strategy, arenas, `unsafe`, destruction (`defer`), managed↔owned interaction |
| M0.4 | Security model | NOT STARTED | `specification/SECURITY_MODEL.md`: capability grant/delegate/verify/revoke semantics, effect system, secret handling, sandbox boundaries, FFI security |
| M0.5 | Execution model | NOT STARTED | `specification/EXECUTION_MODEL.md`: bytecode architecture, VM behavior, runtime responsibilities, native-compilation architecture sketch |
| M0.6 | Specification review & consolidation | NOT STARTED — **gates M1** | re-verify every example against the grammar, resolve contradictions, close/confirm U1–U11 (incl. concurrency-keyword reservation U8 **before the keyword freeze**), consolidated `LANGUAGE_SPEC.md` |

### M0.1 completion notes

- The approved brief sample (`hello.tds`) parses unmodified except for the language-name string required by the rename.
- Grammar verified mechanically: `python3 tests/grammar/check_grammar.py` → 13/13 (harness details in `tests/grammar/README.md`).
- During verification the harness caught examples violating decision D1 (`:=` used for reassignment); the examples and `SYNTAX.md` §7.1 were corrected.
- Nothing is IMPLEMENTED. The harness is a design-verification tool, not compiler code.

---

## M1 — Compiler foundation (Rust) — BLOCKED by M0.6

- Rust workspace under `compiler/` (crate names to be decided then; CLI binary `tide`).
- Lexer with honest diagnostics, full conformance tests for every token rule in `SYNTAX.md` §8.
- Keyword freeze happens here — U8 (concurrency keywords) must be resolved in M0.6 first.
- `.tds` file discovery; `tide.toml` project layout definition.

## M2 — Parser & AST

- Rust parser implementing `GRAMMAR.ebnf` 1:1; AST node per production.
- The Python harness is retired/archived here; its positive+negative cases migrate into `tests/conformance/` as Rust tests.
- Lossless-ish token/AST spans for editor tooling later.

## M3 — Semantic analysis & type checking (spec: M0.2 feeds this)

- Name resolution, unit/`bring` visibility (`open`), prelude shadowing rules.
- Inference engine per M0.2; conversion checks (`as`); Option/Result rules; diagnostics with error codes.

## M4 — Bytecode & VM (spec: M0.3/M0.5 feed this)

- Typed IR → bytecode; stack machine VM in Rust under `runtime/`.
- Memory model enforcement (ownership/borrow/managed), capability checks at effect-performing instructions.
- First honest "TESTED" claims become possible here, per feature, per test.

## M5 — Developer ecosystem

- `tide` CLI (build/run/check/fmt), `tpm` package manager, `tide.toml` manifest.
- VS Code extension in `editor/vscode/`: grammar-connected highlighting (generated from the real grammar, not a decorative theme), diagnostics, LSP server.
- Documentation generator reading `///` comments.

## M6 — Native backend

- LLVM investigation (per brief §7) after the VM pipeline is stable; the language semantics must not change between VM and native paths.
- Platform-specific security limitations documented honestly per brief §6C.

---

## Standing rules for this roadmap

1. Statuses in this file are updated only with evidence (files, test output).
2. No milestone may claim IMPLEMENTED/TESTED without real code and a passing test suite.
3. The brief's approved architectural decisions (VM-first, Rust implementation, hybrid everything) are fixed; changes require a documented technical justification first.
4. No publishing, pushing, or deploying without explicit user permission.
