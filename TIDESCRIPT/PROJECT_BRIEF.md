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
