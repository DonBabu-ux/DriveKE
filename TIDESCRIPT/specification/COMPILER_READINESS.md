# TideScript — Compiler Readiness Notes (M0.1)

| | |
|---|---|
| **Status** | RECOMMENDATION — design guidance. §1's lexer categories are **IMPLEMENTED** in M1, the parser/AST in M2, and foundational semantic analysis in Batch 2 (see `specification/TOOLCHAIN.md`); everything else remains unimplemented design |
| **Milestone** | M0.1 (Prompt 2 §7); lexer categories realised in M1, parser/AST in M2, semantic foundation in Batch 2 |
| **Audience** | The Rust implementation through Batch 2 |

The grammar in [`GRAMMAR.ebnf`](GRAMMAR.ebnf) was written to be directly implementable. This file records the implementation recommendations that follow from its structure. §1's lexer categories exist in `tds-lexer` (M1), the grammar is implemented by `tds-parser`/`tds-ast` (M2), and a foundational semantic checker exists in `tds-sema` (Batch 2). The throwaway Python harness in `tests/grammar/archive/` is historical design-verification evidence, not compiler code. Claims of IMPLEMENTED/TESTED status are reserved for real Rust code with passing tests.

## 1. Lexer token categories

The counts below are the **frozen** inventories of the M0.6 specification.
They are checked mechanically against `specification/SYNTAX.md` by the Rust
test `compiler/crates/tds-lexer/tests/lexer_conformance.rs`, so this table
cannot silently drift away from the specification.

| Category | Members | Notes | Status |
|---|---|---|---|
| Keywords | 42 active + 5 reserved (SYNTAX.md §2) | fixed string table; reserved words must lex as keywords so misuse is a *syntax* error | **IMPLEMENTED** (M1) |
| Identifiers | `[A-Za-z_][A-Za-z0-9_]*` | ASCII-only for 1.0 (D80) | **IMPLEMENTED** (M1) |
| Integer literals | dec / `0x` / `0b` / `0o`, `_` separators | separator rule (L3) enforced in the lexer, not the parser | **IMPLEMENTED** (M1) |
| Float literals | `1.5`, `1e3`, `1_000.5` | digit on both sides of `.` (L4); no type suffixes (D15); `..`/`..=` are range operators, not floats | **IMPLEMENTED** (M1) |
| Text / Char literals | `"`…"`, `'…'` | escape validation (`\n \t \r \0 \\ \" \' \u{…}`) in the lexer | **IMPLEMENTED** (M1) |
| Operators | 15 multi-char + 12 single-char | maximal munch, longest-first table | **IMPLEMENTED** (M1) |
| Punctuation | `; , . ( ) [ ] :` | one meaning per symbol (SYNTAX.md §15) | **IMPLEMENTED** (M1) |
| Trivia | whitespace, `//`, `///`, nested `/* */` | skipped, but doc comments must be *retained* (flagged) for M5 documentation tooling | **IMPLEMENTED** (M1) |
| EOF | — | sentinel token | **IMPLEMENTED** (M1) |

Recommendation: a zero-copy lexer over `&[u8]`/`&str` producing `Token { kind, text, span }`; keyword lookup via a perfect-hash or match on length+prefix.

## 2. Parser architecture

- **Recursive descent, one function per EBNF production.** The grammar was layered deliberately (expression chain §6.1) so precedence is encoded in the call structure; a Pratt engine is an acceptable substitute but must reproduce the exact table, including the non-associative comparison/range levels.
- **One token of lookahead suffices** for every production except: (a) labeled arguments (`ident :` — two tokens), and (b) assignment-vs-expression statements (parse a postfix expression, then check for an assign operator and validate the lvalue shape, as documented in the EBNF). No backtracking is required anywhere in the grammar.
- **Deliberate non-choices:** comparison/range non-associativity (D4) is enforced structurally (single optional operand), so the parser rejects `a < b < c` at parse time with a dedicated diagnostic; the `when` chain (D3) is right-recursive so exactly one `end` closes it.
- The Python prototype demonstrates the architecture end-to-end; the Rust parser should mirror its function structure 1:1 against the EBNF.

## 3. AST node structure (sketch)

```text
Unit      { span, path: Vec<Ident>, imports: Vec<Import>, items: Vec<Item> }
Import    { span, path: Vec<Ident>, alias: Option<Ident> }
Item      = Fn | Const | Var | Record | Enum | TypeAlias | Security
Fn        { span, name, type_params, params: Vec<Param>, ret: Option<TypeExpr>, body: Block }
Record    { span, name, type_params, members: Vec<Field|Method> }
Enum      { span, name, type_params, variants: Vec<Variant>, methods: Vec<Method> }
Security  { span, policy_name, clauses: Vec<Default|Allow|Deny> }
Stmt      = LocalDecl | Assign | ExprStmt | Give | Stop | Next
          | When{chain: Vec<(cond, Block)>, final_else: Option<Block>}
          | While | Loop | For | Each | Block | Unsafe
Expr      = Ident | Literal(Int/Float/Text/Char/Bool/None) | Unit | Tuple
          | Array | FnLit | Unary | Binary | Cast | Call{callee, args}
          | Index{base, args} | Member{base, name-or-tuple-index} | Propagate
TypeExpr  = Named{path, args} | Tuple | Fn | Paren
```

Every node carries a span. The `when` chain should be stored flattened (list of clauses), not nested, to match D3's single-`end` semantics.

## 4. Source location tracking

- `Span { start: ByteOffset, end: ByteOffset }` on **every** token and AST node; line/column derived lazily from a line table (byte offsets are the source of truth; UTF-8 is ASCII-only in M0.1, so offsets are trivial).
- Diagnostics, LSP ranges (M5), and documentation extraction all consume spans; building this in from token one is far cheaper than retrofitting.

## 5. Syntax error recovery (recommendation)

- **Statement level:** on error, record the diagnostic and skip tokens to the next `;` (or a block-opening/closing keyword), then continue — the grammar's mandatory semicolons give natural resynchronization points.
- **Declaration level:** resynchronize at item starters (`fn`, `const`, `var`, `record`, `enum`, `type`, `security`, `bring`, `open`) and at `end`.
- **Block closers** (`end`, `otherwise`, `case`) must never be silently consumed by recovery — D3's single-`end` rule makes `end` placement load-bearing; recovery should treat an unexpected `end` as a hard stop for the current block, not as skippable trivia.
- Target behavior: one parse produces **all** syntax errors in a file, not just the first (the Python prototype currently stops at the first error; that is acceptable for a verification tool, not for the real compiler).

## 6. Diagnostic reporting (recommendation)

- Stable codes assigned per rule, e.g. `TDS-E0001` …, one code per grammar decision that can fail (D1, D3, D4, D7, D9, D15, D20 already imply distinct diagnostics).
- Structure: `code · severity · message · primary span · optional labeled spans · notes`; messages must state the rule, not just the token ("comparison operators are non-associative; parenthesize", as the prototype already emits).
- No silent recovery, no fabricated continuations — engineering rule 5.

## 7. What must be true before M1 claims a working lexer/parser

1. Every production in `GRAMMAR.ebnf` has a corresponding Rust function and an AST node.
2. Every conformance case in `tests/conformance/syntax/` passes as a Rust test (valid → parses; invalid → diagnosed with the expected code).
3. The Python prototype is retired/archived with a note pointing at its replacement.
4. Multiple-errors-per-file recovery demonstrated on at least one intentionally broken program.
