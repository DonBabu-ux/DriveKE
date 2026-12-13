# TideScript (TDS)

A general-purpose programming language with its own syntax, static type system, hybrid memory model, and a security architecture built into the language rather than bolted on. Implemented in Rust; executed on a virtual machine first, with native compilation planned after the core language stabilizes.

> **STATUS — DESIGN PHASE. NOTHING RUNS YET.**
> TideScript exists today as a formal grammar, six specification documents (consolidated spec, syntax, types, memory, security, execution) and verified examples. There is no compiler, no VM, no tooling, and no execution of any kind. Do not expect `tide`, `tpm`, or any command to exist. Milestone status: **M0 (specification) complete as design** — M0.1 through M0.6 are finished and consolidated; **M1 implementation starts only after the M0.6 review is approved**.

## Naming

| Item | Name |
|---|---|
| Language | TideScript |
| Abbreviation | TDS |
| Source extension | `.tds` |
| Compiler CLI (planned) | `tide` |
| Package manager (planned) | `tpm` |
| Project manifest (planned) | `tide.toml` |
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
│   └── EXECUTION_MODEL.md    # execution model (M0.5, design)
├── examples/                 # *.tds files, all grammar-verified
├── tests/grammar/            # throwaway grammar-validation harness (NOT the compiler)
│   └── negative/             # inputs that must be rejected
├── tests/conformance/syntax/ # syntax conformance corpus (parse-level)
├── tests/spec/               # specification consistency checker (design verification)
├── REPORTS/                  # milestone engineering reports
├── compiler/                 # planned: Rust workspace (created at M1)
├── runtime/                  # planned: VM runtime (created at M4)
└── editor/vscode/            # planned: extension (created at M5)
```

Empty/planned directories are deliberately not created until their milestone starts — no fake scaffolding.

## Verify the grammar yourself

```bash
python3 tests/grammar/check_grammar.py                 # prototype regression set
python3 tests/conformance/syntax/run_conformance.py    # Prompt-2 conformance corpus
python3 tests/spec/check_spec_consistency.py           # specification consistency
python3 tests/spec/check_doc_examples.py               # documentation examples vs grammar
```

As of 2026-12-13: **15/15** prototype checks, **43/43** conformance checks (17 valid programs, 26 rejected invalid programs), the specification consistency check passes, and every documented example matches the grammar. Parse-level and document-level verification only — see [`tests/grammar/README.md`](tests/grammar/README.md), [`tests/conformance/syntax/README.md`](tests/conformance/syntax/README.md), and [`tests/spec/README.md`](tests/spec/README.md) for exactly what these do and do not prove.

## Documents

- [`PROJECT_BRIEF.md`](PROJECT_BRIEF.md) — the authoritative brief, preserved verbatim.
- [`specification/LANGUAGE_SPEC.md`](specification/LANGUAGE_SPEC.md) — **the consolidated specification** (entry point): hierarchy, summaries of every area, keyword registry, diagnostics index, decision index D1–D85, change control, and an explicit list of what is not implemented.
- [`specification/SYNTAX.md`](specification/SYNTAX.md) — keywords, lexical rules, precedence, resolved decisions (D1–D85), open questions (U1–U21), error-handling and generics syntax.
- [`specification/TYPE_SYSTEM.md`](specification/TYPE_SYSTEM.md) — type universe, inference, checking rules, conversions, Option/Result, diagnostics catalog (design contract for M3; nothing enforced yet).
- [`specification/MEMORY_MODEL.md`](specification/MEMORY_MODEL.md) — ownership/moves, borrowing, lifetimes, shared & managed memory, GC strategy, arenas, unsafe, destruction (design contract for M3/M4; nothing enforced yet).
- [`specification/SECURITY_MODEL.md`](specification/SECURITY_MODEL.md) — policy-vs-grant, capabilities, effect system, secrets, randomness/crypto, FFI, sandboxing, platform limits (design contract for M3/M5; nothing enforced yet).
- [`specification/EXECUTION_MODEL.md`](specification/EXECUTION_MODEL.md) — pipeline, typed IR, bytecode container and instruction families, VM behavior, runtime duties, native-backend architecture (design contract for M1/M4/M6; nothing implemented yet).
- [`specification/GRAMMAR.ebnf`](specification/GRAMMAR.ebnf) — the normative grammar.
- [`ROADMAP.md`](ROADMAP.md) — what is done, what is next, what is blocked.
- [`REPORTS/`](REPORTS/) — per-milestone engineering reports.

## Engineering rules

This project follows the mandatory rules in `PROJECT_BRIEF.md` §11, including: never claim design as implementation, never fake execution, every implemented feature gets a test, and honest status labels (PROPOSED / APPROVED / IMPLEMENTED / TESTED / VERIFIED) on every artifact.
