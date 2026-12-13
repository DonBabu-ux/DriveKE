# TideScript (TDS)

A general-purpose programming language with its own syntax, static type system, hybrid memory model, and a security architecture built into the language rather than bolted on. Implemented in Rust; executed on a virtual machine first, with native compilation planned after the core language stabilizes.

> **STATUS — DESIGN PHASE. NOTHING RUNS YET.**
> TideScript exists today as a formal grammar, a syntax specification, and verified examples. There is no compiler, no VM, no tooling, and no execution of any kind. Do not expect `tide`, `tpm`, or any command to exist. Milestone status: **M0.1 complete (design)**; the full specification review (M0.6) gates all implementation work.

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
│   ├── LANGUAGE_SPEC.md      # spec index + status dashboard
│   ├── GRAMMAR.ebnf          # formal grammar (normative)
│   ├── SYNTAX.md             # syntax spec: keywords, precedence, decisions
│   ├── TYPE_SYSTEM.md        # pending M0.2
│   ├── MEMORY_MODEL.md       # pending M0.3
│   ├── SECURITY_MODEL.md     # pending M0.4
│   └── EXECUTION_MODEL.md    # pending M0.5
├── examples/                 # *.tds files, all grammar-verified
├── tests/grammar/            # throwaway grammar-validation harness (NOT the compiler)
│   └── negative/             # inputs that must be rejected
├── tests/conformance/        # planned: real conformance suite (M1+)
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
```

As of 2026-12-13: **13/13** prototype checks and **27/27** conformance checks pass (11 valid programs, 16 rejected invalid programs). Parse-level verification only — see [`tests/grammar/README.md`](tests/grammar/README.md) and [`tests/conformance/syntax/README.md`](tests/conformance/syntax/README.md) for exactly what this does and does not prove.

## Documents

- [`PROJECT_BRIEF.md`](PROJECT_BRIEF.md) — the authoritative brief, preserved verbatim.
- [`specification/SYNTAX.md`](specification/SYNTAX.md) — keywords, lexical rules, precedence, resolved decisions (D1–D32), open questions (U1–U14), error-handling and generics syntax.
- [`specification/TYPE_SYSTEM.md`](specification/TYPE_SYSTEM.md) — type universe, inference, checking rules, conversions, Option/Result, diagnostics catalog (design contract for M3; nothing enforced yet).
- [`specification/MEMORY_MODEL.md`](specification/MEMORY_MODEL.md) — ownership/moves, borrowing, lifetimes, shared & managed memory, GC strategy, arenas, unsafe, destruction (design contract for M3/M4; nothing enforced yet).
- [`specification/SECURITY_MODEL.md`](specification/SECURITY_MODEL.md) — policy-vs-grant, capabilities, effect system, secrets, randomness/crypto, FFI, sandboxing, platform limits (design contract for M3/M5; nothing enforced yet).
- [`specification/GRAMMAR.ebnf`](specification/GRAMMAR.ebnf) — the normative grammar.
- [`ROADMAP.md`](ROADMAP.md) — what is done, what is next, what is blocked.
- [`REPORTS/`](REPORTS/) — per-milestone engineering reports.

## Engineering rules

This project follows the mandatory rules in `PROJECT_BRIEF.md` §11, including: never claim design as implementation, never fake execution, every implemented feature gets a test, and honest status labels (PROPOSED / APPROVED / IMPLEMENTED / TESTED / VERIFIED) on every artifact.
