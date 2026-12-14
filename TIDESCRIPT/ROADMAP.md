# TideScript — Roadmap

| | |
|---|---|
| **Last updated** | 2026-12-14 |
| **Overall status** | **M0 (specification) complete as design** and **approved by the user (2026-12-13)**; **M1 (compiler foundation) complete — implemented and tested**; **M2 (parser & AST) complete — implemented and tested**; **Batch 2 (M3 foundation) complete — implemented and tested**; full M3 is next |
| **Hard gate** | M0.6 review approval was required before M1 and was given on 2026-12-13 |

Status vocabulary (from `PROJECT_BRIEF.md` §11): PROPOSED → APPROVED → IMPLEMENTED → TESTED → VERIFIED. A milestone is **COMPLETE (design)** when its specification documents are finished and cross-checked; it is **IMPLEMENTED** only when real code exists with tests.

---

## M0 — Language specification (current phase)

| # | Milestone | Status | Deliverables |
|---|---|---|---|
| M0.1 | Grammar & syntax | **COMPLETE (design)** 2026-12-13 | `specification/GRAMMAR.ebnf` (~90 productions), `specification/SYNTAX.md` (34 active + 8 reserved keywords, precedence table, decisions D1–D24, open questions U1–U14, error-handling + generics + semicolon sections), `specification/COMPILER_READINESS.md` (lexer/parser/AST/recovery/diagnostics recommendations), 6 verified examples, conformance corpus **27/27** (11 valid + 16 invalid), prototype regression set **13/13** |
| M0.2 | Type system | **COMPLETE (design)** 2026-12-13 | `specification/TYPE_SYSTEM.md` (type universe + identity rules, literal typing D25, inference incl. omitted returns, per-construct checking rules D32, checked-arithmetic D26, zero implicit conversions + checked `as` D27, Option/Result + `?` D29, generics, shadowing D30, diagnostics catalog TDS-T0001…16); `when`-expressions adopted D31 (grammar + prototype + conformance updated); suites **13/13** and **30/30** |
| M0.3 | Memory model | **COMPLETE (design)** 2026-12-13 | `specification/MEMORY_MODEL.md` (three allocation tiers D33, structural Copy D34, moves D35, borrows D36, lifetimes D42, deterministic drop + `defer` D37, shared/refcount D40, tracing GC D40, arenas D38, unsafe blocks+`unsafe fn` D39, no implicit clone D41, diagnostics TDS-B0001…10); grammar grew `unsafe fn`, `defer`, `arena`, `&`/`&mut`, `shared`/`managed`; keywords 39+6; suites **14/14** and **36/36** |
| M0.4 | Security model | **COMPLETE (design)** 2026-12-13 | `specification/SECURITY_MODEL.md` (threat model + principles, policy-vs-grant D43, `Capability[K]` handles D44, closed kind taxonomy D45, point-of-use verification + instant revocation D46, no existence oracle D47, `Secret[T]` + zeroization + diagnostics hygiene D48, implicit-unsafe `foreign fn` D49, OS-CSPRNG-only + vetted crypto libs D50, VM/native parity with platform-limitation table D51, effect system D52, host-owned auth interfaces D53, sandbox boundaries, diagnostics TDS-S0001…10); grammar grew `effect` clauses and `foreign fn … from "…"`; keywords 42+5; suites **15/15** and **40/40** |
| M0.5 | Execution model | **COMPLETE (design)** 2026-12-13 | `specification/EXECUTION_MODEL.md` (shared front end + typed IR D54/D55, monomorphized generics D56, stack-machine VM D57, `.tbc` container with versioning + content hash D58, instruction encoding D59, 16-byte tagged value slots D60, frames/closures D61, trap unwinding with destructors D62, deterministic insertion-order iteration D63, strict IEEE-754 D64, runtime memory/capability/sandbox/secret/FFI duties D65–D67, observability hooks D68, LLVM-IR native backend AOT-only D69, VM↔native parity contract D70, sandbox parity/fallback D71, runtime diagnostics TDS-R0001…12); **new** `tests/spec/check_spec_consistency.py` (decision/question/diagnostic/link/keyword consistency, executed) |
| M0.6 | Specification review & consolidation | **COMPLETE (design)** 2026-12-13 — **approved by the user 2026-12-13 (this approved M1)** | `specification/LANGUAGE_SPEC.md` rewritten as the **consolidated specification** (normative hierarchy, program/lexical/declaration summaries, frozen keyword registry, precedence, type/memory/security/execution summaries, diagnostics index, decision index D1–D85, open-question summary, change control, explicit not-implemented list); new `tests/spec/check_doc_examples.py` (every `tds` block in the docs checked against the grammar — found and fixed **3 example defects**); manual contradiction review fixed **10** cross-document defects (CF-1…CF-10); **D72–D85** close U6, U8, U9, U11–U18; suites **15/15**, **43/43**, consistency **all pass**, doc examples **all pass** |

### M0.6 completion notes

- `specification/LANGUAGE_SPEC.md` is now the **consolidated specification** (it used to be only an index). Detail documents remain normative for their own areas; the consolidated file points at them.
- Review method: three mechanical suites (grammar prototype, syntax conformance, specification consistency) plus a new **documentation-example checker**, plus a manual cross-document read of every area.
- Findings: **3 documentation examples** did not match the grammar (EX-1…EX-3) and **10 cross-document contradictions/staleness defects** (CF-1…CF-10) — all fixed and re-verified. No prototype defect was found; in every case the documents were the side that was wrong.
- M0.6 closed **D72–D85** and therefore U6, U8, U9, U11–U18. Outstanding: **U19–U21** (M4/M6).
- The most consequential review choice is **D84**: `match`/pattern matching is deferred (not adopted for 1.0) — `?` plus stdlib helpers carry Option/Result for now, and the `match` keyword stays reserved so user code cannot depend on it. This is flagged for the user's review.
- **M1 was blocked until the user approved this review** (brief §12). The user approved it on **2026-12-13**, which authorized M1; M1 is now complete — see the M1 section below and `REPORTS/M1-COMPILER-FOUNDATION-REPORT.md`.

### M0.5 completion notes

- `specification/EXECUTION_MODEL.md` is the M4/M6 contract: pipeline, typed IR, bytecode container and instruction families, VM behavior, runtime responsibilities, native-backend architecture, toolchain architecture. **Nothing is implemented** — no compiler, bytecode, VM, runtime, or native backend exists.
- M0.5 introduced **no new language syntax**; the grammar, keyword registry (42 active + 5 reserved), and conformance corpus are unchanged by this milestone.
- Added `tests/spec/check_spec_consistency.py` — a real, executed specification-consistency test (decision IDs, open-question IDs, diagnostic-code catalogs, Markdown links, keyword registry ↔ parser prototype). It found and fixed two wrong runtime-code references in the new document before the milestone was closed.
- Suite results after this milestone: prototype **15/15**, conformance **40/40**, spec consistency **all checks passed** (plus a negative control proving the checker fails on injected errors).
- See `REPORTS/M0.5-COMPLETION-REPORT.md`. M0.6 (consolidation & review) was completed on 2026-12-13 and gates M1.

### M0.2 completion notes

- `specification/TYPE_SYSTEM.md` is the M3 contract: rules only, no enforcement exists.
- Resolves U1–U4, U7, U10 (see `SYNTAX.md` §11); `when`-expressions adopted with prototype + conformance verification.
- Suites re-executed after every grammar change: prototype 13/13, conformance 30/30 (parse-level only; no typing is executed anywhere).
- See `REPORTS/M0.2-COMPLETION-REPORT.md`. M0.3 starts only after user review.

### M0.1 completion notes

- The approved brief sample (`hello.tds`) parses unmodified except for the language-name string required by the rename.
- Grammar verified mechanically (at M0.1, against the Python prototype): `tests/grammar/check_grammar.py` → **13/13** and the Prompt-2 conformance corpus `tests/conformance/syntax/run_conformance.py` → **27/27** (both executed 2026-12-13; parse-level verification only). **Both harnesses were archived in M2** when the Rust parser replaced them; the same cases now run in Rust.
- Consolidation changes per Continuation 2, all documented in `SYNTAX.md` §10: bare immutable record fields (D20), `each` collection iteration (D21), array literals (D22), comma-separated index/type-application suffix, explicit no-overloading/no-optional-params rejections (D23/D24); `COMPILER_READINESS.md` added.
- During verification the suites caught and drove fixes for: examples violating D1, a missing index-suffix production, and corpus defects. See `REPORTS/M0.1-COMPLETION-REPORT.md`.
- Nothing is IMPLEMENTED. The prototype suites are design-verification tools, not compiler code.

---

## M1 — Compiler foundation (Rust) — **COMPLETE (implemented + tested) 2026-12-13**

Authorized by the user's M0.6 review approval (2026-12-13).

- **Rust workspace under `compiler/`** — crates `tds-lexer` and `tds-cli` (binary `tide`); **no external dependencies** (`std` only).
- **Lexer** implementing `SYNTAX.md` §8 exactly: ASCII identifiers (D80), the frozen keyword registry (42 active + 5 reserved), decimal/hex/binary/octal/float literals with `_` separators and no type suffixes, text/char literals with the full escape set, `//`/`///`/nested `/* */` comments, maximal-munch operators and punctuation, byte-accurate spans, and the new `TDS-L0001`…`TDS-L0009` diagnostic family.
- **Keyword freeze** — 42 active + 5 reserved, bound by test to `SYNTAX.md` (the Python prototype cross-check was replaced in M2 by the Rust registry cross-check in `tests/spec/check_spec_consistency.py`).
- **`.tds` discovery** and the **`tide.toml` manifest reader** (format specified in `specification/TOOLCHAIN.md`).
- **`tide` CLI** on the D85 surface: `check` (lexical check) and `emit tokens` work; `build`/`run`/`test`/`fmt`/`doc` exist but refuse to run and name their milestone.
- **Tests: 51/51 pass** (19 lexer unit + 14 lexer conformance + 8 CLI unit + 10 CLI end-to-end). Six real defects were found and fixed by these tests — see `REPORTS/M1-COMPILER-FOUNDATION-REPORT.md` §2.
- **Still not implemented:** parser, AST, type/borrow/capability/effect checking, bytecode, VM, runtime, native backend, `tpm`, formatter, doc generator, LSP. **No TideScript program has ever been executed.**

## M2 — Parser & AST — **COMPLETE (implemented + tested) 2026-12-14**

- **Rust parser** (`compiler/crates/tds-parser/`) implementing `GRAMMAR.ebnf` 1:1: recursive descent, **one function per production**, no backtracking.
- **Rust AST** (`compiler/crates/tds-ast/`): one node type per production, **a span on every node**.
- **New `TDS-P0001`…`TDS-P0007` diagnostic family** (D86) and the `TDS-L` catalog moved into `specification/SYNTAX.md` §16.
- **Error recovery**: one parse reports **every** syntax error in a file, not just the first; a missing `;` is *inserted* rather than skipped past; recovery never swallows a block closer (`end`/`otherwise`/`case`).
- **The Python harness is retired**: `tests/grammar/archive/`, `tests/conformance/syntax/archive/`, `tests/spec/archive/`. Its cases migrated to Rust tests; the documentation-example checker was ported to Rust.
- **`tide check` grew from a lexical check into a syntax check**; **`tide emit ast`** prints the parsed tree.
- **Tests: 74/74 pass** (19 lexer unit + 13 lexer conformance + 8 CLI unit + 15 CLI end-to-end + 19 parser). The acceptance criterion "every EBNF production has a Rust function and an AST node" is checked mechanically against the grammar file itself.
- **Still not implemented:** type/borrow/capability/effect checking, bytecode, VM, runtime, native backend, `tpm`, formatter, doc generator, LSP. **No TideScript program has ever been executed.**

See `REPORTS/M2-PARSER-AST-REPORT.md`.

## M3 — Semantic analysis & type checking — **FOUNDATION COMPLETE (implemented + tested) 2026-12-14**

Batch 2 created `tds-sema` and added real name resolution, scopes, declarations, foundational type checking, operator/call/return checks, and exact `TDS-T` diagnostics. `tide check` now runs lex → parse → semantic analysis. See `REPORTS/BATCH2-SEMANTIC-ANALYSIS-REPORT.md`.

- **Implemented:** unit items, imports, parameters and locals; shadowing/duplicate/predeclared rules; nominal record/enum symbols; generic type-argument arity; literal adaptation and range checks; no implicit conversions; operators, casts, propagation, member/index rules; calls with labels and arity; `give` spans, return inference and fall-off; all `TDS-T0001`…`TDS-T0017` codes with exact-code tests.
- **Decisions:** D87 adds `TDS-T0017` for unknown value identifiers and is implemented. U22 remains open; the analyzer is whole-unit/order-independent for item lookup as a recorded implementation assumption.
- **Tests:** 32 semantic tests; 107/107 full Rust workspace tests; specification consistency passes with D1–D87, U1–U22 and 65 diagnostic codes.
- **Still deferred:** full generic instantiation, cross-unit imports, unspecified stdlib APIs, borrow/move/lifetime checking, capability and effect checking, bytecode, VM, runtime and native backend. **No TideScript program has ever been executed.**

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
