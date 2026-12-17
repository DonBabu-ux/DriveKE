# Project Instructions

## DRIVE KE

Before doing any work on the DRIVE KE driving simulator, read [DRIVEKE/PROJECT_BRIEF.md](DRIVEKE/PROJECT_BRIEF.md). It is the authoritative specification supplied by the user and was explicitly requested to be saved in memory.

- Do not overwrite or summarize away the spec.
- Preserve all requirements unless the user explicitly revises them.
- If the user sends a continuation, append it to `DRIVEKE/PROJECT_BRIEF.md`.
- The spec now includes sections 1–21 plus the appended MASTER VISUAL ASSET PRODUCTION PROMPT.
- A user-supplied image named `1000470351.png` could not be read because the current model does not support image input; the user was informed.

## MYLIFEOS (M.Y.O.S.)

Before doing any work on MyLifeOS, read [MYLIFEOS/PROJECT_BRIEF.md](MYLIFEOS/PROJECT_BRIEF.md). It is the authoritative specification supplied by the user and was explicitly requested to be saved in memory.

- Do not overwrite or summarize away the spec.
- Preserve all requirements unless the user explicitly revises them.
- If the user sends a continuation, append it to `MYLIFEOS/PROJECT_BRIEF.md`.
- The spec includes sections 1–26 plus the final non-negotiable requirement.
- The final continuation was received and appended. It renumbers the tail from section 9 onward and adds sections 15–16 plus the final instruction. Implementation is authorized; start by inspecting the repository and Android environment.

## NEXORA — Intelligent Network Platform

Before doing any work on NEXORA, read [NEXORA/PROJECT_BRIEF.md](NEXORA/PROJECT_BRIEF.md). It is the authoritative specification supplied by the user and was explicitly requested to be saved in memory.

- Do not overwrite or summarize away the spec.
- Preserve all requirements unless the user explicitly revises them.
- If the user sends a continuation, append it to `NEXORA/PROJECT_BRIEF.md`.
- The spec is complete (sections 1–19). Section 9 was initially received truncated; the user-provided continuation (completing section 9 and adding sections 10–19, including PART 2/3 markers) has been appended. The truncated stub is preserved in-file for traceability.
- No NEXORA implementation has been started yet. The spec's "First Task" requires producing a comprehensive technical blueprint before any code.

## NEXORA APK access (user request)
- One CI workflow builds and publishes the APK: `.github/workflows/build-release-apk.yml` ("Build & Release NEXORA APK"). It runs on every push to `master`/`main` and on `v*` tags, and updates ONE rolling GitHub Release page (tag `latest`) at `https://github.com/DonBabu-ux/Nexora/releases/tag/latest`, whose asset is `NEXORA-debug.apk`.
- The same workflow also uploads the Actions artifact `NEXORA-debug-apk` (debug-signed, arm64-v8a).
- Frontend native-library versions are pinned exactly in `frontend/package.json` with a committed `frontend/package-lock.json`; CI installs with `npm ci --legacy-peer-deps`. Changing RN library versions without checking RN 0.74.5 compatibility breaks the Android build.

## TIDESCRIPT — General-Purpose Programming Language (formerly HOLLIS)

Before doing any work on TideScript, read [TIDESCRIPT/PROJECT_BRIEF.md](TIDESCRIPT/PROJECT_BRIEF.md). It is the authoritative specification supplied by the user and was explicitly requested to be saved in memory.

- Do not overwrite or summarize away the spec.
- Preserve all requirements unless the user explicitly revises them.
- If the user sends a continuation, append it to `TIDESCRIPT/PROJECT_BRIEF.md`.
- The spec is the master initialization prompt (sections 1–12) plus Continuation 1 (official rename) and Continuation 2 (M0.1 grammar & syntax engineering — the active milestone directive). Naming: language **TideScript**, abbreviation **TDS**, extension `.tds`, CLI `tide`, package manager `tpm`, manifest `tide.toml`; `.tdx` reserved, never used.
- The rename (2026-12-12) was a naming migration only; no approved architectural decision changed (hybrid syntax, static typing + inference, hybrid memory, hybrid security, VM + native, Rust compiler).
- Status: **M0 (specification) COMPLETE as design and APPROVED by the user (2026-12-13)** — M0.1 grammar, M0.2 types, M0.3 memory, M0.4 security, M0.5 execution, M0.6 review/consolidation all finished; the M0.6 review approval is recorded in `TIDESCRIPT/PROJECT_BRIEF.md` and authorized M1. Consolidated spec: `specification/LANGUAGE_SPEC.md`; detail: `GRAMMAR.ebnf` + `SYNTAX.md` (42 active + 5 reserved keywords, decisions D1–D85, open questions U1–U21 with U19–U21 open for M4/M6) + `TYPE_SYSTEM.md` (TDS-T0001…16) + `MEMORY_MODEL.md` (TDS-B0001…10) + `SECURITY_MODEL.md` (TDS-S0001…10) + `EXECUTION_MODEL.md` (TDS-R0001…12) + `TOOLCHAIN.md` (M1: `tide` CLI + `tide.toml`) + `COMPILER_READINESS.md`. M0.6 review fixed 3 doc-example defects and 10 cross-document contradictions (D72–D85 close U6, U8, U9, U11–U18; `match` deferred per D84, concurrency keywords not reserved per D74).
- Status: **M1 (compiler foundation) COMPLETE — implemented and tested (2026-12-13)** — Rust workspace under `TIDESCRIPT/compiler/` (crates `tds-lexer`, `tds-cli` → binary `tide`; no external dependencies). Implemented: the lexer (SYNTAX.md §8 exactly — ASCII identifiers, frozen 42+5 keyword registry, numeric/text/char literals, comments, maximal munch, spans, new `TDS-L0001`…`TDS-L0009` diagnostics), `.tds` discovery, the `tide.toml` manifest reader, and the D85 CLI surface (`check` and `emit tokens` work; `build`/`run`/`test`/`fmt`/`doc` refuse to run and name their milestone). Tests: **51/51 Rust tests pass** (19 lexer unit + 14 lexer conformance + 8 CLI unit + 10 CLI end-to-end); the four design suites still pass (15/15, 43/43, consistency, doc examples). The tests found and fixed 6 real defects. **Still not implemented: parser, AST, type/borrow/capability/effect checking, bytecode, VM, runtime, native backend, `tpm`, formatter, doc generator, LSP — no TideScript program has ever been executed.** M2 (Rust parser + AST) is next; the Python prototype is retired there.
- Engineering status labels (PROPOSED/APPROVED/IMPLEMENTED/TESTED/VERIFIED) are mandatory; never present design as implementation.
- Status update (2026-12-14): **M2 (Rust parser + AST) COMPLETE — implemented and tested**; **Batch 2 / M3 foundation COMPLETE — implemented and tested**. Workspace now has `tds-ast`, `tds-parser`, `tds-sema` (`analyzer`, `diagnostic`, `types`, `symbols`, `builtins`) and `tds-cli`. `tide check` runs lex → parse → semantic analysis; `emit tokens`/`emit ast` remain; `build`/`run`/`test`/`fmt`/`doc` still refuse. Implemented semantic scope: name resolution, scopes, declarations, foundational type checking, operators/calls/returns, and exact `TDS-T0001`…`TDS-T0017` diagnostics. Decision D87 added `TDS-T0017` (unknown value identifier); U22 remains open (whole-unit item lookup is an implementation assumption). Tests: **107/107 Rust tests pass** and spec consistency passes with D1–D87, U1–U22, 65 diagnostic codes, 42+5 keywords. Reports: `REPORTS/M2-PARSER-AST-REPORT.md`, `REPORTS/BATCH2-SEMANTIC-ANALYSIS-REPORT.md`. Still not implemented: full type checking, borrow/capability/effect checking, bytecode, VM, runtime, native backend, `tpm`, formatter, doc generator, LSP — no TideScript program has ever been executed.
