# TideScript (TDS)

A general-purpose programming language with its own syntax, static type system, hybrid memory model, and a security architecture built into the language rather than bolted on. Implemented in Rust; executed on a virtual machine first, with native compilation planned after the core language stabilizes.

> **STATUS — M1 IN PROGRESS. NO TIDECRIPT PROGRAM HAS EVER RUN.**
> TideScript exists today as a formal grammar, seven specification documents (consolidated spec, syntax, types, memory, security, execution, toolchain), verified examples, and — since M1 — a **real Rust lexer and the `tide` CLI**. The CLI currently **lexes only**: `tide check` and `tide emit tokens` work; `build`, `run`, `test`, `fmt`, and `doc` are not implemented and say so. There is no parser, no type checker, no VM, and no execution of any kind. Milestone status: **M0 (specification) complete as design** (approved by the user on 2026-12-13) and **M1 (compiler foundation) in progress** — the lexer, the keyword freeze, `.tds` discovery and the `tide.toml` manifest reader are implemented and tested.

## Naming

| Item | Name |
|---|---|
| Language | TideScript |
| Abbreviation | TDS |
| Source extension | `.tds` |
| Compiler CLI | `tide` (exists since M1 — lexing only) |
| Package manager (planned) | `tpm` (M5 — does not exist yet) |
| Project manifest | `tide.toml` (format and reader exist since M1) |
| Implementation language | Rust |

`.tdx` is reserved for possible future use and is not the source extension.

## What TideScript looks like

```tds
unit app.main;

bring core.console;

const application: Text := "TideScript";
var counter: Int32 := 0;

fn greet(name: Text) -> Text do
    give "Welcome to " + name;
end

fn main() -> Void do
    console.print(greet(application));

    when counter < 5 do
        console.print("Application ready");
    otherwise do
        console.print("Check application state");
    end
end
```

Distinctive traits: word-delimited blocks (`do … end`), `unit`/`bring` module system, `give` for returns, `when`/`otherwise` conditionals, `:=` declares vs `=` reassigns, words for logic (`and`/`or`/`not`), no `null` (Option only), and a deny-by-default `security` capability block that is part of the language itself.

## Repository layout

```text
TIDESCRIPT/
├── PROJECT_BRIEF.md          # authoritative spec record (verbatim user brief + continuations)
├── README.md                 # this file
├── ROADMAP.md                # milestone status
├── specification/
│   ├── LANGUAGE_SPEC.md      # consolidated specification (M0.6) + status dashboard
│   ├── GRAMMAR.ebnf          # formal grammar (normative)
│   ├── SYNTAX.md             # syntax spec: keywords, precedence, decisions
│   ├── TYPE_SYSTEM.md        # type system (M0.2, design)
│   ├── MEMORY_MODEL.md       # memory model (M0.3, design)
│   ├── SECURITY_MODEL.md     # security model (M0.4, design)
│   ├── EXECUTION_MODEL.md    # execution model (M0.5, design)
│   ├── TOOLCHAIN.md          # `tide` CLI + `tide.toml` manifest (M1)
│   └── COMPILER_READINESS.md # implementation recommendations (M0.1, partly realised)
├── examples/                 # *.tds files, all grammar-verified
├── tests/grammar/            # throwaway grammar-validation harness (NOT the compiler)
│   └── negative/             # inputs that must be rejected
├── tests/conformance/syntax/ # syntax conformance corpus (parse-level)
├── tests/spec/               # specification consistency checker (design verification)
├── REPORTS/                  # milestone engineering reports
├── compiler/                 # Rust workspace (M1): tds-lexer + tds-cli (`tide`)
├── runtime/                  # planned: VM runtime (created at M4)
└── editor/vscode/            # planned: extension (created at M5)
```

Empty/planned directories are deliberately not created until their milestone starts — no fake scaffolding.

## Build and test the compiler (M1)

```bash
cd compiler
cargo build          # builds the `tide` binary
cargo test           # 51 tests: lexer unit, lexer conformance, CLI unit, CLI end-to-end
```

```bash
cd compiler
./target/debug/tide check ../examples/control_flow.tds   # lexical check → exit 0
./target/debug/tide emit tokens ../examples/hello.tds     # print the token stream
./target/debug/tide build                                # exit 2: "not implemented yet" (M3/M4)
```

Requires a Rust toolchain (1.70+; developed against 1.100). The workspace has **no external dependencies** — `std` only.

## Verify the grammar yourself

```bash
python3 tests/grammar/check_grammar.py                 # prototype regression set
python3 tests/conformance/syntax/run_conformance.py    # Prompt-2 conformance corpus
python3 tests/spec/check_spec_consistency.py           # specification consistency
python3 tests/spec/check_doc_examples.py               # documentation examples vs grammar
```

As of 2026-12-13: **15/15** prototype checks, **43/43** conformance checks (17 valid programs, 26 rejected invalid programs), the specification consistency check passes, every documented example matches the grammar, and **51/51** Rust tests pass. The Python suites are parse-level and document-level verification; the Rust suites are lexer-level and CLI-level verification. **Neither executes a TideScript program** — see [`tests/grammar/README.md`](tests/grammar/README.md), [`tests/conformance/syntax/README.md`](tests/conformance/syntax/README.md), and [`tests/spec/README.md`](tests/spec/README.md) for exactly what these do and do not prove.

## Documents

- [`PROJECT_BRIEF.md`](PROJECT_BRIEF.md) — the authoritative brief, preserved verbatim.
- [`specification/LANGUAGE_SPEC.md`](specification/LANGUAGE_SPEC.md) — **the consolidated specification** (entry point): hierarchy, summaries of every area, keyword registry, diagnostics index, decision index D1–D85, change control, and an explicit list of what is not implemented.
- [`specification/SYNTAX.md`](specification/SYNTAX.md) — keywords, lexical rules, precedence, resolved decisions (D1–D85), open questions (U1–U21), error-handling and generics syntax.
- [`specification/TYPE_SYSTEM.md`](specification/TYPE_SYSTEM.md) — type universe, inference, checking rules, conversions, Option/Result, diagnostics catalog (design contract for M3; nothing enforced yet).
- [`specification/MEMORY_MODEL.md`](specification/MEMORY_MODEL.md) — ownership/moves, borrowing, lifetimes, shared & managed memory, GC strategy, arenas, unsafe, destruction (design contract for M3/M4; nothing enforced yet).
- [`specification/SECURITY_MODEL.md`](specification/SECURITY_MODEL.md) — policy-vs-grant, capabilities, effect system, secrets, randomness/crypto, FFI, sandboxing, platform limits (design contract for M3/M5; nothing enforced yet).
- [`specification/EXECUTION_MODEL.md`](specification/EXECUTION_MODEL.md) — pipeline, typed IR, bytecode container and instruction families, VM behavior, runtime duties, native-backend architecture (design contract for M4/M6; nothing implemented yet).
- [`specification/TOOLCHAIN.md`](specification/TOOLCHAIN.md) — the `tide` CLI surface and the `tide.toml` manifest format: what is implemented in M1, what belongs to M4/M5, and the exit codes and diagnostics.
- [`specification/GRAMMAR.ebnf`](specification/GRAMMAR.ebnf) — the normative grammar.
- [`ROADMAP.md`](ROADMAP.md) — what is done, what is next, what is blocked.
- [`REPORTS/`](REPORTS/) — per-milestone engineering reports.

## Engineering rules

This project follows the mandatory rules in `PROJECT_BRIEF.md` §11, including: never claim design as implementation, never fake execution, every implemented feature gets a test, and honest status labels (PROPOSED / APPROVED / IMPLEMENTED / TESTED / VERIFIED) on every artifact.
