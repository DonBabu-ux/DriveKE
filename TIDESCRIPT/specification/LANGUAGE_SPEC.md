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
| `EXECUTION_MODEL.md` | Bytecode, VM behavior, runtime duties, native-backend architecture | M0.5 | **NOT WRITTEN** |

## Ground rules for this specification set

1. `GRAMMAR.ebnf` is normative for syntax; the prose documents defer to it.
2. Every design statement carries a status label (PROPOSED / APPROVED / RESOLVED-Mx / RESERVED / DEFERRED) per `PROJECT_BRIEF.md` §11.
3. No document claims IMPLEMENTED or VERIFIED for anything that does not exist as tested code.
4. Nothing here is implemented yet. The only executed artifact in the repository is the grammar-validation harness in `tests/grammar/` (a design tool, not compiler code).
