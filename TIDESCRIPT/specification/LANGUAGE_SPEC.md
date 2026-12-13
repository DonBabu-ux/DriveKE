# TideScript — Language Specification Index

This file indexes the specification set and records the status of each document. At M0.6 it becomes the consolidated specification (brief §10, stage M0.6). It intentionally contains no language content of its own — content lives in the documents below.

| Document | Covers | Milestone | Status |
|---|---|---|---|
| [`GRAMMAR.ebnf`](GRAMMAR.ebnf) | Formal, normative grammar (lexical + syntactic) | M0.1 | APPROVED (design), verified 13/13 + 27/27 |
| [`SYNTAX.md`](SYNTAX.md) | Keyword registry, lexical rules, precedence, resolved decisions D1–D24, open questions U1–U14, generics + error-handling syntax | M0.1 | APPROVED (design) |
| [`COMPILER_READINESS.md`](COMPILER_READINESS.md) | Lexer categories, parser architecture, AST sketch, spans, error recovery, diagnostics (recommendations) | M0.1 | RECOMMENDATION (not implemented) |
| [`TYPE_SYSTEM.md`](TYPE_SYSTEM.md) | Type universe, identity/compatibility, literal typing, inference, per-construct checking, conversions + traps, Option/Result, generics, shadowing, diagnostics catalog | M0.2 | APPROVED (design) — nothing enforced |
| [`MEMORY_MODEL.md`](MEMORY_MODEL.md) | Allocation tiers, ownership/moves, borrowing, lifetimes, shared & managed memory, GC strategy, arenas, unsafe, destruction | M0.3 | APPROVED (design) — nothing enforced |
| [`SECURITY_MODEL.md`](SECURITY_MODEL.md) | Threat model, policy-vs-grant, capabilities, effect system, secrets, randomness/crypto, auth interfaces, FFI, sandboxing, platform limits | M0.4 | APPROVED (design) — nothing enforced |
| [`EXECUTION_MODEL.md`](EXECUTION_MODEL.md) | Compilation pipeline, typed IR, bytecode container + instruction families, VM behavior, runtime duties, native-backend architecture, toolchain architecture | M0.5 | APPROVED (design) — nothing implemented or executed |

## Ground rules for this specification set

1. `GRAMMAR.ebnf` is normative for syntax; the prose documents defer to it.
2. Every design statement carries a status label (PROPOSED / APPROVED / RESOLVED-Mx / RESERVED / DEFERRED) per `PROJECT_BRIEF.md` §11.
3. No document claims IMPLEMENTED or VERIFIED for anything that does not exist as tested code.
4. Nothing here is implemented yet. The only executed artifacts in the repository are the grammar-validation harness in `tests/grammar/`, the syntax conformance runner in `tests/conformance/syntax/`, and the specification consistency checker in `tests/spec/` (design-verification tools, not compiler code).

## Consistency checking (M0.5)

`tests/spec/check_spec_consistency.py` mechanically checks this specification set:

1. every `D<n>` decision referenced anywhere is defined exactly once in the master log (`SYNTAX.md` §10);
2. every `U<n>` open question referenced anywhere is defined in the open-questions table (`SYNTAX.md` §11);
3. every `TDS-<family><nnnn>` diagnostic code referenced anywhere is defined in its family catalog, with no duplicates and no gaps;
4. every relative Markdown link inside `TIDESCRIPT/` resolves to an existing file;
5. the keyword registry (`SYNTAX.md` §2) matches the keyword sets used by the parser prototype, and the declared keyword counts are correct.

It is a **specification test**, not a compiler test: it proves the documents agree with each other, not that any TideScript program runs.
