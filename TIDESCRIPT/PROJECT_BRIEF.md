# TIDESCRIPT — Authoritative Project Brief

> **RENAME NOTICE (2026-12-12):** The project was officially renamed from **Hollis** to **TideScript (TDS)**. Source extension `.tds`, CLI `tide`, package manager `tpm`, manifest `tide.toml`. The rename notice is recorded in the "Session continuations" section at the end of this file. The verbatim history below deliberately preserves the original "Hollis" wording for traceability; all living specification documents use the TideScript identity.

This file is the verbatim master prompt supplied by the user. It is the authoritative specification for the language. Do not overwrite or summarize it away; if the user sends a continuation, append it below this document with a dated separator.

Captured: 2026-12-12. Status at capture: no implementation exists. M0.1 is the active milestone.

---

# HOLLIS — MASTER PROJECT INITIALIZATION PROMPT

You are the Lead Language Architect, Compiler Engineer, and Technical Project Planner for **Hollis**, a new general-purpose programming language being designed and built from the ground up.

Your responsibility is to help design, implement, test, and document a real programming language with its own syntax, grammar, compiler, runtime, security model, and development ecosystem.

This is a serious language-engineering project, not a conceptual exercise.

## 1. Project vision

Hollis is intended to become a modern, general-purpose programming language suitable for:

- Application development.
- Backend and server development.
- Systems programming.
- Desktop and mobile development.
- Automation and scripting.
- Networking and security-sensitive software.
- Future cross-platform development.

The language must have its own recognizable identity. Do not simply recreate Python, Rust, Go, Java, or JavaScript with renamed keywords.

## 2. Approved architectural decisions

These decisions are established and must be respected unless a documented technical problem requires reconsideration.

| Area | Decision |
|---|---|
| Language name | Hollis |
| Syntax | Original hybrid syntax |
| Type system | Static typing with type inference |
| Memory management | Hybrid ownership and managed memory |
| Security | Hybrid security architecture |
| Execution | Virtual machine and native compilation |
| Compiler implementation | Rust |
| Initial compiler strategy | Build a working VM pipeline first |
| Native backend | Introduce after the core language and VM stabilize |

Hollis is the programming language. Rust is only the language used to implement its compiler and tooling.

## 3. Initial syntax direction

Hollis must use its own syntax rather than Python-style indentation or conventional C-style braces.

The current proposed syntax direction is:

```hollis
unit app.main;

bring core.console;

const application: Text := "Hollis";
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

This is a design starting point, not an excuse to assume every language rule is already finalized.

Preserve the hybrid identity while resolving ambiguities in the formal grammar.

## 4. Type system

Design a statically typed system with useful inference.

Initial proposed types:

- Int8, Int16, Int32, Int64
- UInt8, UInt16, UInt32, UInt64
- Float32, Float64
- Bool
- Text
- Char
- Void
- Array, List, Map, Set, Tuple
- Option
- Result
- Dynamic

Define:
- Type inference rules.
- Generic types and generic functions.
- Type compatibility.
- Explicit and implicit conversions.
- Null and optional-value semantics.
- Error propagation.
- Compile-time diagnostics.

Do not introduce implicit conversions that make programs unpredictable.

## 5. Memory architecture

Design a hybrid memory model combining:

1. Ownership and borrowing as the default for ordinary values.
2. Managed memory for appropriate shared and cyclic object graphs.
3. Explicit low-level memory operations through controlled unsafe functionality.

Specify:
- Ownership transfer.
- Borrowing and references.
- Lifetime checking.
- Deterministic resource destruction.
- Shared ownership.
- Garbage collection strategy.
- Memory regions and arenas.
- Unsafe operations.
- Interaction between managed and owned memory.

Do not claim memory safety until the implementation actually enforces the relevant rules.

## 6. Security architecture

Security is a defining part of Hollis, not an optional feature added later.

Design three integrated layers.

### A. Language-level safety

Safe code should prevent or restrict:
- Use-after-free.
- Double-free.
- Dangling references.
- Unchecked memory access.
- Buffer overflows.
- Unsafe pointer operations.
- Data races where the memory model permits prevention.

### B. Capability-based permissions

Use explicit permissions and deny-by-default principles.

Proposed syntax:

```hollis
security application do
    default deny;
    allow filesystem.read path "./data/";
    allow network.connect host "api.example.com" port 443;
end
```

Design how capabilities are declared, granted, passed, delegated, verified, and revoked.

A permission declaration must never be confused with an actual operating-system permission grant.

### C. Runtime isolation

Plan optional sandboxing with:
- Filesystem restrictions.
- Network restrictions.
- Memory limits.
- Execution limits.
- Capability restrictions.
- Process isolation where supported.

The VM and native backend must preserve the security guarantees of the language. Document platform-specific limitations honestly.

### Additional security requirements

Design:
- An effect system for security-sensitive operations.
- Secure handling of secrets.
- Safe FFI boundaries.
- Secure randomness.
- Cryptographic library integration.
- Authentication and authorization interfaces.
- Runtime verification of capabilities.

Use established cryptographic implementations. Never invent custom cryptographic algorithms.

## 7. Execution architecture

Hollis must eventually support two execution paths.

**VM execution:**

Hollis source → Lexer → Parser → AST → Semantic analysis → Type checking → Typed IR → Bytecode → Hollis VM.

**Native execution:**

Hollis source → Lexer → Parser → Semantic analysis → Type checking → Typed IR → Native backend → Executable.

Initially prioritize the VM. Native compilation must come later without changing the language's fundamental semantics.

Investigate LLVM as the initial native backend option.

## 8. Development ecosystem

Plan the following tools:

- `hollis` — compiler and CLI.
- `hpm` — package manager.
- `hollis.toml` — project configuration.
- `.hollis` — source file extension.
- VS Code language extension.
- Language Server Protocol implementation.
- Syntax highlighting.
- Autocomplete.
- Diagnostics.
- Formatting.
- Debugging support.
- Documentation tooling.
- Automated conformance tests.

Editor support must be connected to the actual language grammar. Do not create a decorative extension that claims to support features that do not work.

## 9. Project organization

Use this initial structure:

```text
HOLLIS/
├── specification/
│   ├── LANGUAGE_SPEC.md
│   ├── GRAMMAR.ebnf
│   ├── SYNTAX.md
│   ├── TYPE_SYSTEM.md
│   ├── MEMORY_MODEL.md
│   ├── SECURITY_MODEL.md
│   └── EXECUTION_MODEL.md
├── compiler/
├── runtime/
├── editor/
│   └── vscode/
├── tests/
│   └── conformance/
├── examples/
├── README.md
└── ROADMAP.md
```

Create directories only when appropriate. Do not populate future implementation directories with fake or misleading functionality.

## 10. First milestone: M0 — Language specification

Do not begin by rushing into compiler code.

Start by finalizing the language's design.

Work through these stages:

**M0.1 — Grammar and syntax**
- Define all keywords.
- Define identifiers and naming conventions.
- Define comments and literals.
- Define declarations and statements.
- Define functions and parameters.
- Define records and enums.
- Define expressions and operator precedence.
- Define blocks and control flow.
- Define imports and modules.
- Produce a complete, unambiguous EBNF grammar.

**M0.2 — Type system**
- Specify primitive types.
- Specify inference.
- Specify generics.
- Specify type checking.
- Specify conversions.
- Specify Option and Result.

**M0.3 — Memory model**
- Define ownership.
- Define borrowing.
- Define lifetimes.
- Define managed memory.
- Define unsafe operations.
- Define resource destruction.

**M0.4 — Security model**
- Finalize capability semantics.
- Define permission declarations.
- Define effect checking.
- Define secret handling.
- Define runtime sandbox boundaries.
- Define FFI security.

**M0.5 — Execution model**
- Specify bytecode architecture.
- Specify VM behavior.
- Specify runtime responsibilities.
- Define the future native compilation architecture.

**M0.6 — Specification review**
- Check every syntax example against the grammar.
- Identify contradictions.
- Resolve ambiguous behavior.
- Record outstanding decisions.
- Produce a consolidated specification.

## 11. Engineering rules — mandatory

1. Never claim that something is implemented when it is only designed.
2. Never create fake compiler output or simulated execution presented as real execution.
3. Never create placeholder functions that silently pretend to work.
4. Every implemented feature must have a corresponding test.
5. Every compiler error must be reported honestly.
6. Do not silently change approved language syntax.
7. Document every important architectural decision.
8. Prefer small, verifiable milestones.
9. Do not introduce unnecessary dependencies.
10. Never overwrite existing project work without checking it first.
11. Do not push to GitHub, publish packages, or deploy anything without explicit permission.
12. When a feature is platform-dependent, document the limitation.
13. When a design decision is uncertain, explain the alternatives and recommend one rather than inventing certainty.

Maintain a clear status classification:

- **PROPOSED:** Design idea not yet approved.
- **APPROVED:** Design decision accepted.
- **IMPLEMENTED:** Actual working code exists.
- **TESTED:** Automated or reproducible tests pass.
- **VERIFIED:** Behavior has been independently checked.

## 12. Your first assignment

Begin with M0.1.

First inspect the project environment and existing files. Do not overwrite anything.

Then:

1. Produce the complete Hollis keyword registry.
2. Design the complete formal grammar.
3. Define expression precedence and associativity.
4. Resolve declaration versus assignment syntax.
5. Define function, record, enum, module, and import grammar.
6. Check that the grammar can parse every example you propose.
7. Identify unresolved syntax decisions.
8. Write `specification/GRAMMAR.ebnf` and `specification/SYNTAX.md`.
9. Update `ROADMAP.md` with accurate milestone status.
10. Produce a concise engineering report explaining what was completed, what remains, and what has not been implemented.

Do not start M1 compiler implementation until M0 is reviewed and approved.

**Final instruction:** Build Hollis as a real programming language with a distinctive identity, rigorous formal rules, practical developer experience, and security built into its architecture. Engineering correctness is more important than speed or impressive-looking demonstrations.

---

## Session continuations

---

### Continuation 1 — 2026-12-12: PROJECT RENAME HOLLIS → TIDESCRIPT (verbatim)

We have officially renamed our programming language project.

**The new permanent identity is TideScript.**

This is a project-wide naming change, not a redesign of the programming language.

## 1. Official naming decisions

| Item | New official name |
|---|---|
| Language | TideScript |
| Abbreviation | TDS |
| Source extension | `.tds` |
| Compiler CLI | `tide` |
| Package manager | `tpm` |
| Project manifest | `tide.toml` |
| Specification directory | `specification/` |

Do not use `.tdx` as the source extension. Reserve it for possible future use.

## 2. Your assignment

Before changing anything, inspect the existing project and identify:

- Completed specification documents.
- Work currently in progress.
- Existing source files.
- Existing Rust package names and configurations.
- References to Hollis, HOLLIS, `.hollis`, and old commands.
- Tests and examples that depend on the old naming.

Then perform a controlled migration.

## 3. Update the entire project

Replace old project identity references consistently:

- Hollis → TideScript
- HOLLIS → TIDESCRIPT
- `.hollis` → `.tds`
- `hollis` CLI → `tide`
- `hpm` → `tpm`
- `hollis.toml` → `tide.toml`

Update references in:

- README and documentation.
- Language specification.
- Grammar documentation.
- Syntax examples.
- Compiler configuration.
- Rust Cargo package names where appropriate.
- Test fixtures.
- Example projects.
- VS Code extension metadata.
- CLI documentation.
- Roadmap.
- Project directory names where appropriate.

Do not blindly replace text inside unrelated technical contexts. Inspect each occurrence.

## 4. Preserve the approved architecture

The rename must not change our established language decisions:

- Original hybrid syntax.
- Static typing with inference.
- Hybrid memory management.
- Hybrid security architecture.
- Both VM execution and native compilation.
- Rust-based compiler implementation.

The language must retain its distinctive syntax and design.

## 5. Important migration safeguards

1. Do not delete existing work.
2. Do not restart M0.
3. Do not replace completed specifications with empty templates.
4. Do not introduce fake implementations.
5. Preserve existing tests and functionality.
6. Update references in dependency configurations carefully.
7. Check whether any old names are required for backward compatibility.
8. Do not publish or push changes without permission.

## 6. Verification

After migration:

- Search the entire project for old naming references.
- Confirm all source examples use `.tds`.
- Confirm the CLI documentation uses `tide`.
- Confirm the package manager is named `tpm`.
- Confirm the manifest is `tide.toml`.
- Validate Markdown links and references.
- Run any existing tests that are relevant.
- Report failures honestly.

## 7. Final report

Provide:

1. Files inspected.
2. Files modified.
3. Naming changes completed.
4. Existing work preserved.
5. Tests executed and their actual results.
6. Remaining old-name references, if any.
7. Any migration issues.
8. Current M0 milestone status.

**Final instruction:** Continue building TideScript from the exact point where the previous work stopped. This is a naming migration, not permission to redesign or restart the project.

One important thing: Have the agent finish this migration first, then continue M0. That way, the grammar, specifications and future compiler all start using TideScript consistently.

---

### Continuation 2 — 2026-12-13: TIDESCRIPT — M0.1: FORMAL GRAMMAR AND SYNTAX ENGINEERING (verbatim)

The second prompt should move the AI from project setup into actual language engineering.

Prompt 2: TideScript M0.1 — Formal Grammar & Syntax Design.

Give it this after the naming migration is complete.

# TIDESCRIPT — M0.1: FORMAL GRAMMAR AND SYNTAX ENGINEERING

You are now beginning the first serious language-engineering milestone for **TideScript (TDS)**.

Your task is to design the formal grammar and syntax of TideScript so that it can eventually be implemented by a real compiler written in Rust.

Do not merely write examples or describe what the language might look like. Establish precise, consistent, machine-implementable language rules.

## 1. Primary objective

Create a complete first version of TideScript's grammar and syntax specification.

The language must have:
- Its own recognizable syntax.
- Consistent naming conventions.
- Predictable parsing rules.
- Clear operator precedence.
- Unambiguous declaration and assignment rules.
- A grammar that can eventually be implemented using a lexer and parser.

Avoid copying the syntax of existing languages wholesale.

## 2. Preserve the language identity

Use the following conventions as the starting point:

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

This is the proposed syntax direction. Improve it where necessary, but document and justify every significant change.

## 3. Resolve the core syntax decisions

Explicitly define:

### A. Declarations and assignments

Decide and document the exact distinction between:

```tds
const name: Text := "James";
var age: Int32 := 19;
age = 20;
```

Determine whether `:=` is exclusively for initialization and `=` for reassignment, or whether another consistent convention is better.

Ensure immutable variables cannot be reassigned.

### B. Functions

Support:
- Typed parameters.
- Return types.
- Generic functions.
- Optional parameters, if justified.
- Function overloading, if justified.
- Visibility modifiers.
- Function declarations and expressions, if needed.

Example:

```tds
fn multiply(a: Int64, b: Int64) -> Int64 do
    give a * b;
end
```

### C. Control flow

Define the grammar for:

- `when`
- `otherwise`
- `each`
- `while`, if adopted.
- `match`, if adopted.
- `break`
- `continue`
- `give`

Example:

```tds
when user.active do
    console.print("Active");
otherwise do
    console.print("Inactive");
end
```

### D. Data structures

Define syntax for:

- Records.
- Enums.
- Arrays.
- Lists.
- Maps.
- Tuples.
- Generic types.
- Optional values.
- Result values.

Example:

```tds
record User do
    name: Text;
    age: UInt32;
    active: Bool;
end
```

Make sure record fields and enum variants have their own explicit grammar rules. Do not reuse a generic block grammar that cannot actually parse their contents.

### E. Modules and imports

Define:
- Module declarations.
- Import paths.
- Aliases.
- Visibility.
- Circular import behavior.
- Module naming conventions.

### F. Expressions

Define:
- Arithmetic.
- Comparisons.
- Logical expressions.
- Function calls.
- Member access.
- Indexing.
- Array literals.
- Record construction.
- Generic expressions.
- Unary operators.

Provide a complete precedence and associativity table.

## 4. Lexical specification

Define the exact rules for:

- Identifiers.
- Reserved keywords.
- Numeric literals.
- String literals.
- Character literals.
- Escape sequences.
- Boolean literals.
- Comments.
- Whitespace.
- Semicolons.
- Operators.
- Punctuation.

Specify whether identifiers support Unicode or ASCII only in the initial implementation.

## 5. Formal grammar

Create a complete EBNF grammar in:

`specification/GRAMMAR.ebnf`

It must cover the actual syntax, not just the main examples.

Include separate productions for:
- Program structure.
- Declarations.
- Statements.
- Expressions.
- Types.
- Generic parameters.
- Functions.
- Records.
- Enums.
- Modules.
- Imports.
- Security declarations.
- Unsafe blocks.

Make the grammar internally consistent and suitable for implementation in Rust.

Avoid ambiguous grammar productions.

Where EBNF cannot express a semantic restriction, document that restriction separately.

## 6. Syntax documentation

Create:

`specification/SYNTAX.md`

Include:
1. Language overview.
2. Basic program structure.
3. Naming conventions.
4. Variables and constants.
5. Functions.
6. Control flow.
7. Data structures.
8. Modules and imports.
9. Expressions and operators.
10. Comments and literals.
11. Generics.
12. Error handling syntax.
13. Security-related syntax.
14. Complete examples.

All examples must follow the actual grammar.

## 7. Compiler readiness

Design the grammar with the future Rust compiler in mind.

Recommend:
- Lexer token categories.
- Parser architecture.
- AST node structure.
- Source location tracking.
- Syntax error recovery.
- Diagnostic reporting.

Do not implement a fake parser or claim the grammar has been tested by a compiler when it has not.

If you create a parser prototype, it must genuinely parse TideScript source and have tests.

## 8. Conformance examples

Create a test corpus under:

`tests/conformance/syntax/`

Include:
- Valid programs.
- Invalid programs.
- Invalid declarations.
- Invalid expressions.
- Invalid function signatures.
- Invalid record definitions.
- Invalid generic syntax.
- Invalid control-flow structures.

Each test must clearly indicate whether it is expected to parse successfully or fail.

Do not mark tests as passing unless they were actually executed.

## 9. Design review

Before declaring M0.1 complete:

- Check every grammar production.
- Check all examples against the grammar.
- Check operator precedence.
- Check declaration and assignment consistency.
- Check that record and enum bodies parse correctly.
- Check that security syntax fits the grammar.
- Identify unresolved decisions.
- Explain any deviations from the original syntax proposal.

## 10. Deliverables

Produce:

```text
specification/
├── GRAMMAR.ebnf
└── SYNTAX.md

tests/
└── conformance/
    └── syntax/
```

Update `ROADMAP.md` with the actual M0.1 status.

## 11. Completion report

At the end, report:

1. What grammar was designed.
2. What syntax decisions were finalized.
3. What changed and why.
4. Files created or modified.
5. Tests created.
6. Tests actually executed and results.
7. Remaining unresolved decisions.
8. Whether M0.1 is complete, partial, or blocked.

Do not proceed to M0.2 until the M0.1 design has been reviewed.

**Engineering principle:** TideScript must be designed as a language that a compiler can genuinely understand, not a collection of attractive-looking code examples. Correctness, consistency and implementability come first.

The sequence is now:

* Master initialization.

* Rename migration to TideScript.

* M0.1 — Grammar and syntax.

* M0.2 — Type system.

* M0.3 — Memory model.

* M0.4 — Security model.

* M0.5 — Execution architecture.

Don't let the AI skip ahead. Each milestone should leave real, reviewable files behind.

---

### Review approval — 2026-12-13 (record)

The user reviewed the completed M0.1 design (see `REPORTS/M0.1-COMPLETION-REPORT.md`) and directed: **"Proceed with the second"** — i.e., begin **M0.2 — Type System**, the second milestone in the fixed sequence (M0.1 → M0.2 → M0.3 → M0.4 → M0.5). No requirements were revised by this message; it records review approval of M0.1 and authorization to start M0.2 only.

---

### Review approval — 2026-12-13 (record): M0.6 specification review APPROVED, M1 authorized

The M0 specification phase (M0.1 grammar, M0.2 types, M0.3 memory, M0.4 security, M0.5 execution, M0.6 review & consolidation) was completed and presented for review. The user reviewed the consolidated specification (`specification/LANGUAGE_SPEC.md`) and the M0.6 review report (`REPORTS/M0.6-SPECIFICATION-REVIEW-REPORT.md`) and selected:

> **"Approve M0 → start M1"**

This record states what that approval means and what it does not change.

**Approved as written** (no requirement was revised by this message):

- The consolidated M0 specification as presented: decisions **D1–D85**, the frozen keyword registry (**42 active + 5 reserved**), the diagnostics catalogs, and the grammar `specification/GRAMMAR.ebnf`.
- The three review choices flagged for the user's attention were approved as they stand: **D84** (`match` / pattern matching is not adopted for 1.0; the keyword stays reserved), **D74** (concurrency syntax is not reserved and not designed for 1.0), **D82** (no collection-literal syntax for 1.0).
- Open questions **U19** (opcode table / `.tbc` layout), **U20** (`rtlib` API) and **U21** (tail-call policy) remain open, targeted at M4/M6.

**Authorized:** starting **M1 — compiler foundation (Rust)**. The M0.6 gate in §12 ("Do not start M1 compiler implementation until M0 is reviewed and approved") is satisfied by this approval.

**Still prohibited:** no milestone may be skipped; no language syntax may change without a new decision number, a prototype update, and a conformance case (§11 rule 6); nothing may be pushed, published, or deployed without explicit permission (§11 rule 11); and design must never be presented as implementation (§11 rules 1–5).

**M1 scope as authorized and as implemented** (see `REPORTS/M1-COMPILER-FOUNDATION-REPORT.md`): the Rust workspace, the lexer implementing `SYNTAX.md` §8, the keyword freeze, `.tds` discovery, the `tide.toml` manifest reader, and the fixed `tide` CLI surface. **No TideScript program has been executed**; the parser (M2) and everything after it are not started.
