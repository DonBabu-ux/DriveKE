# TIDESCRIPT — Syntax Specification (M0.1)

| | |
|---|---|
| **Status** | APPROVED (design). Grammar, lexical rules and diagnostic families are implemented in Rust through Batch 2; any unimplemented rule is labelled as such in §16 |
| **Milestone** | M0.1 — Grammar and syntax |
| **Normative grammar** | [`GRAMMAR.ebnf`](GRAMMAR.ebnf) |
| **Version** | 0.1.0-m0.1 (2026-12-12) |
| **Supersedes** | Nothing. Extends the syntax sample in `PROJECT_BRIEF.md` §3 without changing any approved construct. |

This document is the human-readable, normative companion to `GRAMMAR.ebnf`. Where this document and the EBNF disagree, the EBNF wins and this document must be corrected.

Every decision below carries a status from the engineering vocabulary in `PROJECT_BRIEF.md` §11:

- **APPROVED** — present in the user's approved master prompt.
- **RESOLVED-M0.1** — a gap the approved material did not settle; decided in M0.1, subject to confirmation at the M0.6 review.
- **PROPOSED** — recommended direction, awaiting user approval; **not** part of the grammar.
- **RESERVED** — keyword is locked now to prevent future breakage; semantics deferred to a later M0 stage.
- **DEFERRED** — deliberately out of M0.1 scope, with a named owner milestone.

---

## 1. Design identity (why the syntax looks like this)

TideScript's syntax is a deliberate hybrid:

- **Word-delimited blocks** (`do … end`, `when … do … end`) instead of C braces or Python indentation. Delimiters are explicit tokens, so formatting is free and parser diagnostics are precise.
- **Sentence-like keywords** with a consistent vocabulary: modules are `unit`s, you `bring` dependencies into scope, functions `give` their result, conditionals are `when`/`otherwise`.
- **`:=` introduces a fresh binding; `=` reassigns an existing one.** This distinction is load-bearing (§7).
- **Words for logic, symbols for arithmetic:** `and`, `or`, `not` — there are no `&&`, `||`, `!` operators.
- **Safety-biased defaults:** required initializers, statement-level assignment, non-associative comparisons, no `null`, explicit types at unit scope.

Nothing here recreates Python, Rust, Go, Java, or JavaScript wholesale; the combination of `unit`/`bring`/`do`-`end`/`give`/`when`-`otherwise`/`:=` vs `=` is TideScript's own.

---

## 2. Keyword registry (normative)

**APPROVED baseline.** These ten keywords appear in the approved syntax sample and are locked:

```
unit  bring  const  var  fn  do  end  give  when  otherwise
```

**RESOLVED-M0.1.** Active keywords added by this specification to complete the grammar:

| Keyword | Role |
|---|---|
| `loop` `while` `for` `each` `in` | iteration — `for` ranges, `each` collections (D21); `in` doubles as the membership operator in expressions |
| `stop` `next` | leave loop early / advance to next iteration |
| `and` `or` `not` | logical operators (word-form only) |
| `true` `false` `none` | boolean literals; `none` is the absent-value literal (§9.4) |
| `as` | explicit type conversion in expressions; alias in `bring … as` |
| `record` `enum` `case` | user-defined product types, sum types, and their variants |
| `type` | type alias declaration |
| `open` | visibility modifier: item is visible outside its unit |
| `security` `default` `allow` `deny` | capability declaration block |
| `unsafe` | opens an unsafe block; also prefixes `unsafe fn` declarations (M0.3) |

**RESOLVED-M0.3 — memory-model keywords** (activated with the M0.3 memory model; see [`MEMORY_MODEL.md`](MEMORY_MODEL.md) §12):

| Keyword | Role |
|---|---|
| `managed` | allocation prefix for garbage-collected objects (`managed T(...)` → `Managed[T]`) |
| `shared` | allocation prefix for reference-counted objects (`shared T(...)` → `Shared[T]`) |
| `defer` | scoped cleanup block: `defer do … end` |
| `arena` | memory region block: `arena do … end` |
| `mut` | exclusive-borrow marker: `&mut e` |

**RESOLVED-M0.4 — security keywords** (activated with the M0.4 security model; see [`SECURITY_MODEL.md`](SECURITY_MODEL.md) §12):

| Keyword | Role |
|---|---|
| `effect` | declares the security effects a function requires: `fn f(…) -> T effect filesystem.read do … end` |
| `foreign` | declares a native function without a body: `foreign fn c_puts(t: Text) -> Int32;` |
| `from` | names the native library a `foreign fn` links against: `from "libc"` |

**RESERVED-M0.1** (keyword locked, **no grammar production yet** — using one of these as an identifier is a syntax error, and no code can depend on their eventual meaning):

| Keyword | Reserved for | Owner milestone |
|---|---|---|
| `match` | pattern matching on enums/Option/Result | M0.2/M0.6 |
| `trait` `impl` | polymorphism / shared behavior | M0.2 |
| `self` | explicit receiver, should one ever be required | M0.2/M0.3 |
| `capability` | first-class capability syntax, once the runtime capability API is fixed (U17) | M0.6 |

Count: **42 active keywords, 5 reserved.** Type names (`Text`, `Int32`, `Option`, `List`, …) are **not** keywords — they are predeclared identifiers resolved by the type checker (§8.6). This keeps the keyword registry small and stable.

---

## 3. Files, units, and imports

**APPROVED** (from the sample): a source file begins with a mandatory unit declaration, followed by `bring` imports, followed by items.

```tds
unit app.main;              // exactly one per file, first declaration

bring core.console;         // binds the name `console` -> unit core.console
bring app.helpers as help;  // alias binding (RESOLVED-M0.1)
```

- `bring` imports **units** (modules). It binds the **last segment** of the dotted path (or the alias) to that unit; members are then accessed by qualification: `console.print(…)`, `help.utility_fn(…)`.
- Unit names and path segments are `lower_snake_case` (§10). The file location must correspond to the unit path (a dotted path maps to directories); the compiler enforces this from M1 onward.
- Item-level selective imports (`bring core.console.print;`) are **not adopted** for 1.0 (D79): `bring` imports whole units, and qualified access covers the use case.
- **Circular imports:** the grammar places no restriction on which units may `bring` which, so import cycles are grammatical. Policy (RESOLVED-M0.1 as a recommendation, to be confirmed with M0.2 name resolution): cycles are *permitted* and resolved by the compiler as a fixed-point over declarations, like Rust's crate-internal module graph; a cycle that is genuinely unresolvable (e.g., a constant whose value depends on itself) is a semantic error reported honestly, not silently broken. This is a semantic-level rule the EBNF cannot express.
- Re-exports are **not adopted** for 1.0 (D79) — a unit re-exports by being `open`.

**RESOLVED-M0.1 — visibility:** every top-level item may be prefixed with `open`. Without `open`, an item is visible only inside its own unit. Cross-unit access requires `open` on the item. Member-level visibility inside records/enums follows the type's own visibility (no per-field modifiers in M0.1). Alternatives considered: Rust-style `pub` (rejected: too Rust-identical), `export` (rejected: collides conceptually with the import side, which `bring` already covers). `open` was chosen to fit the short-English-word vocabulary.

---

## 4. Comments

| Form | Meaning | Status |
|---|---|---|
| `// line` | line comment | APPROVED (implied) |
| `/// line` | doc comment; attaches to the following declaration | RESOLVED-M0.1 |
| `/* … */` | block comment, **nests** | RESOLVED-M0.1 |

Doc-comment attachment and extraction are documentation-tooling concerns (M5+); M0.1 only fixes the lexical form.

---

## 5. Declarations

### 5.1 Bindings: `const` / `var`, `:=` vs `=`

**APPROVED** (from the sample):

```tds
const application: Text := "TideScript";   // immutable binding
var counter: Int32 := 0;               // mutable binding
```

**RESOLVED-M0.1:**

- `:=` **declares** a fresh binding and requires an initializer. There is no uninitialized-declaration syntax; a declared value always has one.
- `=` **assigns** to an existing `var` binding (statement, §7). Assignment to a `const` is a type-checking error (M0.2 diagnostics), not a parse error.
- Local declarations inside function bodies may omit the type annotation: `var total := 0;` — inferred (rules in M0.2).
- **Unit-level declarations MUST be annotated:** `var counter: Int32 := 0;` — the type is part of the unit's interface. Rationale: local inference keeps code light; the public surface stays explicit and reviewable. (Inference at unit scope may be revisited at M0.2 with concrete inference rules; changing it then would be a visible, documented decision.)
- Compound assignment operators `+= -= *= /= %=` exist as sugar for `x = x <op> y` and are **statements**.
- **Immutability is enforced semantically, not syntactically.** The grammar admits `application = "other";` as a statement (an lvalue assignment); whether the target is a `const` binding, a bare record field, or a `var` is symbol information, so the *type checker* (M0.2 rules, M3 implementation) rejects it with a diagnostic. The grammar cannot express this restriction — it is documented here per the EBNF's "semantic restrictions" note. No such assignment will ever be silently accepted; until the checker exists, no claim of enforcement is made.

### 5.2 Functions

**APPROVED** (from the sample): `fn name(param: Type, …) -> Type do … end`. The return-type annotation is optional in the grammar; when omitted, the return type is inferred, and a function that falls off the end returns `Void` (M0.2 §4).

- Parameters are immutable bindings by default; mutability of parameters is an M0.3 (memory model) decision.
- A function's last statement need not be `give`; falling off the end is a typing question (M0.2). `give;` (no expression) is legal grammar-wise and will mean "return the `Void` value" once M0.2 fixes Void's value semantics.
- No `main` magic at the grammar level. Convention: the entry point is `fn main` in unit `app.main`; enforcement arrives with the compiler (M1+).
- **Effect clause (D52, M0.4):** `fn f(…) -> T effect filesystem.read, network.connect do … end` declares the security effects a function requires; it sits after the optional return type and before `do`. `foreign fn` declarations (D49) carry the effect `ffi.call` implicitly. Semantics in [`SECURITY_MODEL.md`](SECURITY_MODEL.md) §4.
- **Optional parameters and overloading are not part of 1.0** (D23/D24, reaffirmed in M0.6 by D83): every parameter is required, and every function name denotes exactly one signature.

### 5.3 Type aliases

```tds
type Meters = Float64;            // RESOLVED-M0.1
open type UserId = UInt64;
```

Note the deliberate split: type aliases use `=`; value bindings use `:=`. Aliases are transparent; opaque (`newtype`) wrappers are **not adopted** for 1.0 (D81) — they interact with the memory model and are better designed with it.

### 5.4 Records

```tds
record Point do                   // RESOLVED-M0.1 syntax, APPROVED concept
    var x: Float64;
    var y: Float64;

    fn squared_distance(other: Point) -> Float64 do
        var dx := x - other.x;    // fields of the receiver are in scope
        var dy := y - other.y;
        give dx * dx + dy * dy;
    end
end
```

- **Field grammar (D20, revised in M0.1 consolidation):** fields have their own production, not a reused block grammar. A **bare** field is immutable; the `var` prefix makes it mutable; `const` is **not valid inside a record body** (immutability is the default there — `const` remains the unit-level immutable binding). Rationale: inside a type body the only question is mutability, so the keyword disappears unless needed; this matches the consolidated M0.1 direction (`record User do name: Text; … end`). Fields require a type annotation. A field without an initializer must be supplied at construction; a field with an initializer (default) may be omitted:

  ```tds
  record Settings do
      name: Text;                // bare: immutable, required at construction
      var retries: Int32 := 3;   // mutable, may be omitted at construction
  end

  fn main() -> Void do
      var s := Settings(name: "db");          // retries defaults to 3
      var s2 := Settings(name: "db", retries: 5);
  end
  ```

- **Construction is a call with labeled fields** — `Point(x: 1.0, y: 2.0)` — not a struct-literal with braces. This keeps `{ }` out of the language entirely and matches the labeled-argument call syntax (§8.4).
- Methods are declared inside the record body with **no receiver parameter**; the receiver's fields are directly in scope. Calls read `p.squared_distance(q)`. Functions declared in a record body without using receiver state will simply be associated functions, callable as `Point.make(…)` — the distinction is a type-checking matter (M0.2), not a syntax one.
- Generics: `record Box[T] do … end` (§11).

### 5.5 Enums

```tds
enum Shape do                     // RESOLVED-M0.1 syntax
    case Circle(radius: Float64);
    case Rectangle(width: Float64, height: Float64);
    case Nothing;
end

fn main() -> Void do
    var unit_circle := Shape.Circle(radius: 1.0);   // qualified variant
end
```

- Variants are introduced with `case` and carry **named payloads only** in M0.1 (positional payloads rejected — they make future pattern matching and labeled construction ambiguous).
- Variants are referenced **qualified** by the enum name. Unqualified variant access is **PROPOSED** but deferred: it creates name-collision questions (two enums may both have `case None`) that belong with M0.2's namespace rules.
- Enums may declare methods like records (semantics — how methods see variant payloads — is defined together with `match` in M0.2).

---

## 6. Expressions and operator precedence

### 6.1 Precedence table (normative)

Lowest binds loosest. All binary operators are left-associative **except** the marked rows.

| # | Level | Operators | Associativity | Notes |
|---|---|---|---|---|
| 1 | assignment | `=` `+=` `-=` `*=` `/=` `%=` | right | **statement only** — an assignment has no value |
| 2 | logical or | `or` | left | short-circuit (M0.2 semantics) |
| 3 | logical and | `and` | left | short-circuit (M0.2 semantics) |
| 4 | comparison | `==` `!=` `<` `<=` `>` `>=` `in` | **non-associative** | `a < b < c` is a syntax error |
| 5 | bitwise or | `\|` | left | |
| 6 | bitwise xor | `^` | left | |
| 7 | bitwise and | `&` | left | |
| 8 | range | `..` `..=` | **non-associative** | exclusive / inclusive; `a..b..c` is a syntax error |
| 9 | shift | `<<` `>>` | left | |
| 10 | additive | `+` `-` | left | `+` is also Text concatenation (typing: M0.2) |
| 11 | multiplicative | `*` `/` `%` | left | |
| 12 | unary prefix | `-` `not` | prefix | `-x.y` ≡ `-(x.y)` (postfix binds tighter) |
| 13 | conversion | `as` | left | binds **tighter** than unary: `-x as Int64` ≡ `-(x as Int64)` |
| 14 | postfix | call `f(…)`, index `a[i]`, member `a.b`, tuple `t.0`, propagate `e?` | left | highest |

Consequences worth stating explicitly:

- **Comparison chaining is illegal** (`when a < b < c do` will not parse). This removes the `a < b < c` reading ambiguity at zero semantic cost. Parenthesize when comparing a comparison (rare).
- **Bitwise operators bind tighter than comparisons** (`a & b == c` parses as `(a & b) == c`, Go-style — the opposite of C's famous trap).
- `in` serves both iteration (`for i in xs`) and membership (`when x in xs do`); it sits at comparison level.

### 6.2 Grouping, tuples, unit

| Form | Meaning |
|---|---|
| `(e)` | parenthesized expression |
| `(a, b)` | 2-tuple expression; `(a,)` is a 1-tuple |
| `[a, b, c]` | Array literal (D22); `[]` is the empty array; trailing comma allowed |
| `when c do a otherwise do b end` | conditional **expression** (D31, M0.2); every branch is `do`-prefixed; `otherwise` mandatory; chains reuse the single-`end` rule |
| `&e` / `&mut e` | shared / exclusive **borrow** (D36, M0.3); the operand is a postfix expression (`&p.x`, `&xs[0]`) |
| `shared T(…)` / `managed T(…)` | allocation-tier prefix (D33, M0.3): reference-counted / garbage-collected handle |
| `()` | the unit literal — the **value** of type `Void` |
| `(A, B)` in type position | tuple type; `(T,)` is a 1-tuple type; `()` is **not** a type — the unit type is spelled `Void` |
| `t.0` `t.1` … | tuple element access (`.` + integer is reserved for tuple positions; `a.b` remains member access) |
| `a[i]` / `a[i, j]` | indexing; comma-separated index arguments also admit explicit generic type application `f[T, U](…)` — the index-vs-type-application split is an M0.2 typing decision |
| `List`/`Map`/`Set` literals | **none** — type syntax exists (`List[T]`, `Map[K, V]`, `Set[T]`), and collections are built with constructor calls; literal syntax is **not adopted** for 1.0 (D82) |

### 6.3 Conversion

`expr as Type` is the explicit conversion operator (numeric casts, `as Text`, …). The *set* of legal conversions, and whether any implicit conversions exist, are M0.2 decisions (per the brief: no unpredictable implicit conversions).

### 6.4 Labeled arguments

Call arguments may be positional or labeled: `f(x)`, `f(width: 2.0, height: 3.0)`. Record construction is the primary labeled call; whether ordinary functions accept labels is an M0.2 semantic decision. A trailing comma is allowed in every list.

### 6.5 Anonymous functions

An anonymous function is an expression: `fn(x: Int32) -> Int32 do give x * 2; end` — same shape as a declaration minus the name, and no type parameters in M0.1. How closures capture their environment is a memory-model decision (M0.3); whether they require a return-type annotation is shared with U4.

### 6.6 Propagation operator `?`

`expr?` (postfix) is grammar-reserved for Option/Result propagation. Its semantics (what it does on `none`/error, where it may appear) are an **M0.2** decision. The grammar admits it now so M0.2 cannot silently reshape postfix syntax.

---

## 7. Statements

| Statement | Form | Status |
|---|---|---|
| local binding | `var x [: T] := e;` / `const x [: T] := e;` | RESOLVED-M0.1 (annotation optional locally, mandatory at unit scope) |
| assignment | `lvalue = e;` / `lvalue += e;` … | RESOLVED-M0.1 — statement only |
| expression statement | `e;` | APPROVED (implied by sample: `console.print(…);`) |
| return | `give [e];` | APPROVED (`give e;`); bare `give;` RESOLVED-M0.1 |
| leave loop | `stop;` | RESOLVED-M0.1 |
| next iteration | `next;` | RESOLVED-M0.1 |
| conditional | `when … do … [otherwise …] end` | APPROVED; chain rule below |
| pre-test loop | `while e do … end` | RESOLVED-M0.1 |
| forever loop | `loop do … end` | RESOLVED-M0.1 |
| iteration (ranges) | `for ident in e do … end` | RESOLVED-M0.1 |
| iteration (collections) | `each ident in e do … end` | RESOLVED-M0.1 (D21, Prompt-2 consolidation) |
| block | `do … end` | RESOLVED-M0.1 (plain scoped block) |
| unsafe | `unsafe do … end` | RESOLVED-M0.1 / semantics M0.3 (D39) |
| scoped cleanup | `defer do … end` | RESOLVED-M0.3 (D37) |
| arena / region | `arena do … end` | RESOLVED-M0.3 (D38) |

**Assignment is not an expression.** `x = y` is a statement with no value. This makes `when x = y do` (accidental assignment in a condition) a *syntax* error instead of a bug class. The cost is that idioms like `while (line = read()) …` cannot be written; TideScript accepts that trade.

**Loop-leaving vocabulary.** What C-family languages call `break`/`continue` are `stop`/`next` in TideScript. There are no `break`/`continue` keywords; the mapping is exactly: `stop` = break, `next` = continue, `give` = return. This preserves the short-English-word identity (`give`/`stop`/`next` sit alongside `when`/`otherwise`/`bring`).

**Iteration split (D21).** `for i in 0 .. 9` iterates numeric ranges; `each item in collection` iterates the elements of a collection (`Array`, `List`, `Map`, `Set`, `Text`). Both bind a single identifier in M0.1 — destructuring patterns arrive with `match` (M0.2).

### 7.1 The `when` chain rule (important)

A `when`/`otherwise` chain is **one construct closed by exactly one `end`** — `otherwise when` continues the chain without nesting a second `end`:

```tds
when total > 100 do
    total = 100;
otherwise when total > 50 do
    total = 50;
otherwise when total > 20 do
    total = 20;
otherwise do
    total = 0;
end                     // <- the single terminator for the whole chain
```

Rationale: the alternative (each `when` carrying its own `end`) produces `end end end` pyramids and ambiguous recovery. The chain is right-recursive in the grammar (`when_clause`), so the terminator is unambiguous. **`when` exists in two disjoint positions (D31, adopted at M0.2):** statement position (branches are statement lists, `otherwise` optional) and expression position (branches are single expressions, `otherwise` **mandatory** — `var m := when flag do 1 otherwise 0 end;`). The positions cannot be confused, so no ambiguity arises; branch typing lives in [`TYPE_SYSTEM.md`](TYPE_SYSTEM.md) §5.8.

---

## 8. Lexical rules

### 8.1 Identifiers

`[A-Za-z_][A-Za-z0-9_]*` — ASCII only, and that stands for 1.0 (D80). Unicode identifiers remain unadopted (they would require an XID-based rule and a normalization policy). Raw identifiers (`r#type`) are not provided; if a name collides with a keyword, pick another name.

### 8.2 Naming conventions (lint-level, not grammar-level)

| Construct | Convention | Example |
|---|---|---|
| units / path segments | `lower_snake` | `app.main`, `core.console` |
| functions, vars, consts, params | `lower_snake` | `squared_distance` |
| records, enums, aliases, type params | `PascalCase` / upper single letter | `Point`, `Box[T]` |
| enum variants | `PascalCase` | `Shape.Circle` |

The grammar cannot and does not enforce case; the formatter/linter (M5) will. This is stated to keep the EBNF honest.

### 8.3 Comments

See §4. Comments may appear between any two tokens; they do not affect parsing.

### 8.4 Numeric literals

| Form | Examples | Notes |
|---|---|---|
| decimal | `0` `42` `1_000_000` | `_` must separate two digits |
| hexadecimal | `0xFF` `0xDEAD_beef` | |
| binary | `0b1010_1010` | |
| octal | `0o755` | |
| float | `3.14` `1.0e-9` `1e3` `1_000.5` | digit required on **both** sides of `.`; `1.` and `.5` are errors; `1e3` is a float |

There are **no type suffixes** (`42i64` does not exist). Literal typing (default integer width, inference) is an **M0.2** decision — flagged in §12 because `var x := 5;` currently has no specified type.

### 8.5 Text and character literals

- Text: double quotes — `"TideScript\n"`. Escapes: `\n` `\t` `\r` `\0` `\\` `\"` `\'` `\u{1F600}` (1–6 hex digits).
- Char: single quotes — `'A'`, `'\n'`, `'\u{00E9}'`.
- String interpolation is **DEFERRED** (M0.2/M5); concatenation via `+` is available.
- Raw strings / multiline strings are **not adopted** for 1.0 (D80).

### 8.6 Predeclared identifiers (not keywords)

`Void` `Bool` `Text` `Char` `Int8`…`Int64` `UInt8`…`UInt64` `Float32` `Float64` `Dynamic` `Option` `Result` `Array` `List` `Map` `Set` — resolved by the type checker from an implicit prelude (no `bring` needed, matching the approved sample which uses `Text`/`Int32` bare). Whether user code may shadow these is an **M0.2** namespace decision. `Tuple` from the brief's type list is realized as the `(A, B)` type syntax rather than a name.

### 8.7 Semicolons

See §15 for the normative semicolon and punctuation rules: `;` is required after every simple statement and item; block forms end with `end`.

### 8.8 Security declaration syntax

**APPROVED** (from the brief):

```tds
security application do
    default deny;
    allow filesystem.read path "./data/";
    allow network.connect host "api.example.com" port 443;
    deny filesystem.write path "/";
end
```

Capability parameter values are literals in M0.1 (constant expressions are an M0.4 decision). `security` blocks are unit-level only in M0.1; nested/narrowed grants are an M0.4 design item. A `security` block is a *declaration of intent* — it grants nothing at the OS level by itself (brief §6B).

---

## 9. Grammar cross-check (assignment step 6)

All example files in [`/examples`](../examples) parse under `GRAMMAR.ebnf`:

| File | Exercisess |
|---|---|
| `hello.tds` | the **verbatim approved sample** from the brief — proves no syntax drift |
| `control_flow.tds` | `for`+range, `each` (D21), array literal (D22), `while`, `loop`/`stop`, `next`, `when` chains (single `end`), block statement |
| `records_enums.tds` | bare immutable fields + `var` fields with defaults (D20), methods, labeled construction, enums with named payloads, qualified variants |
| `generics_options.tds` | generic record + generic functions, `fn` types, tuples, `?` propagation, `none`, `Option.some` |
| `security.tds` | `security` block, `default deny`, parameterized `allow`/`deny` |
| `modules.tds` | `bring` with alias, `open` visibility, type alias, doc comments, top-level `open const` |

Verification is mechanical, not rhetorical. The suites execute against the **real
Rust parser** (`compiler/crates/tds-parser/`), which implements this grammar
1:1:

```
cd compiler
cargo test -p tds-parser --test conformance          # 45/45 pass (2026-12-14)
cargo test -p tds-parser --test negative             #   7/7 pass (2026-12-14)
cargo test -p tds-parser --test production_coverage  #   6/6 pass (2026-12-14)
cargo test -p tds-parser --test doc_examples         #   1/1 pass (2026-12-14)
```

- `tests/conformance/syntax/` — the Prompt-2 conformance corpus: 17 valid programs and 28 invalid programs covering declarations, expressions, function signatures, records, enums, generics, control flow, security, and reserved-keyword misuse. Every invalid case asserts a **specific** `TDS-P` diagnostic code.
- `tests/grammar/negative/` — seven programs the grammar must reject.
- `production_coverage` — reads this file's EBNF and proves that **every** production has a Rust function and an AST node.
- `doc_examples` — every ` ```tds ` block in every Markdown document under `TIDESCRIPT/` parses (or is rejected, where the document says it must be).

**What these suites are:** grammar validation for the specification documents and for the parser itself. **What they are not:** the TideScript compiler, a type checker, or any form of execution. No program is run, no output produced, no semantics tested.

Before M2, these suites ran against a throwaway Python prototype; it was archived in `tests/grammar/archive/` when the Rust parser superseded it.

---

## 10. Resolved decision log (M0.1 additions)

| # | Decision | Rationale | Status |
|---|---|---|---|
| D1 | `:=` declares (initializer required); `=` reassigns; assignment is statement-only | kills the `=`-in-condition bug class; makes initialization total | RESOLVED-M0.1 |
| D2 | Unit-level bindings must be annotated; local bindings may infer | explicit API surface, light locals | RESOLVED-M0.1 |
| D3 | `when`/`otherwise` chain closes with a single `end` | avoids `end end end`; unambiguous right recursion | RESOLVED-M0.1 |
| D4 | Comparison and range operators are non-associative | `a < b < c` has no safe reading; refuse it syntactically | RESOLVED-M0.1 |
| D5 | `open` = visibility modifier; default is unit-private | fits word-vocabulary; alternatives `pub`/`export` rejected | RESOLVED-M0.1 |
| D6 | Record construction is a labeled call `Point(x: 1.0)`; no braces anywhere | keeps `{ }` out of the language; unifies with labeled args | RESOLVED-M0.1 |
| D7 | Enum payloads named-only; variants referenced qualified | unambiguous construction + future match patterns | RESOLVED-M0.1 |
| D8 | Methods have no receiver parameter; receiver fields in scope | matches sample vocabulary; explicit `self` reserved as escape hatch | RESOLVED-M0.1 |
| D9 | Type params use `[T]`; indexing uses `a[i]`; disjoint contexts | avoids `List<T>`/`a<i>` lexer ambiguity | RESOLVED-M0.1 |
| D10 | Words for logic (`and` `or` `not`); no `&&` `\|\|` `!` | identity + removes C precedence folklore | RESOLVED-M0.1 |
| D11 | Bitwise ops bind tighter than comparisons (Go-style) | removes the C `a & b == c` trap | RESOLVED-M0.1 |
| D12 | `.` + integer = tuple element access (`t.0`) | member grammar stays identifier-based otherwise | RESOLVED-M0.1 |
| D13 | Types are predeclared identifiers, not keywords; no `null` literal; `none` keyword | small keyword registry; absence via `Option` only | RESOLVED-M0.1 |
| D14 | Type aliases use `=` (values use `:=`) | syntactic separation of type- and value-level binding | RESOLVED-M0.1 |
| D15 | No type suffixes on literals; no numeric default decided yet | literal typing is an M0.2 inference decision | RESOLVED-M0.1 |
| D16 | `for` binds a single identifier; destructuring waits for `match` | keeps M0.1 grammar pattern-free | RESOLVED-M0.1 |
| D17 | Security parameter values are literals | constant-expression policy lands with M0.4 | RESOLVED-M0.1 |
| D18 | Trailing commas allowed in every list | pragmatic diffs | RESOLVED-M0.1 |
| D19 | Anonymous `fn` expressions allowed (no name, no type params in M0.1) | higher-order functions need literals; capture semantics deferred to M0.3 | RESOLVED-M0.1 |
| D20 | Record fields: **bare field = immutable**, `var` prefix = mutable; `const` invalid in record bodies | Prompt-2 consolidation; inside a type body mutability is the only question — the keyword disappears unless needed | RESOLVED-M0.1 |
| D21 | `each item in collection` for collection iteration; `for i in range` for numeric ranges | Prompt-2 names `each` explicitly; the split reads naturally and keeps range arithmetic out of collection iteration | RESOLVED-M0.1 |
| D22 | Array literal `[a, b, c]`, `[]` empty; List/Map/Set literals deferred (U13) | arrays need literal syntax for ergonomics; Map/Set literal shapes interact with M0.2 collection semantics | RESOLVED-M0.1 |
| D23 | **No function overloading** in M0.1 | overloading + inference = complex call resolution; distinct names, generics, and future `trait`s (M0.2) cover the need; revisit at M0.2 | RESOLVED-M0.1 (rejection) |
| D24 | **No optional parameters** in M0.1 | record-field defaults cover constructor defaults; optional params complicate call sites; can be added later as a superset without breaking code | RESOLVED-M0.1 (rejection) |
| D25 | Default literal types `Int64`/`Float64`; context adaptation with fit check; integer literals never become floats | resolves U2; one predictable default, explicit narrowing | RESOLVED-M0.2 → [`TYPE_SYSTEM.md`](TYPE_SYSTEM.md) §3 |
| D26 | Checked integer arithmetic: overflow, `/0`, `%0`, bad shifts **trap** | security-first; wrapping explicit later | RESOLVED-M0.2 → TYPE_SYSTEM.md §5.5, §6.3 |
| D27 | Zero implicit conversions; `as` is checked | resolves U10 per brief §4 | RESOLVED-M0.2 → TYPE_SYSTEM.md §6 |
| D28 | No subtyping; nominal records/enums, structural tuples/fn types | predictable checking | RESOLVED-M0.2 → TYPE_SYSTEM.md §2.2 |
| D29 | `none` + bare constructors `some`/`ok`/`err` (qualified forms stay valid) | resolves U3 | RESOLVED-M0.2 → TYPE_SYSTEM.md §7 |
| D30 | Shadowing allowed for user names; predeclared names unshadowable | resolves U7 | RESOLVED-M0.2 → TYPE_SYSTEM.md §9 |
| D31 | `when`-expressions adopted (mandatory `otherwise`, single-`end` chain) | resolves U1; verified by the prototype | RESOLVED-M0.2 → TYPE_SYSTEM.md §5.8 |
| D32 | Mutability = root-`var` **and** per-field `var`; tuples immutable | keeps D20 meaningful through composition | RESOLVED-M0.2 → TYPE_SYSTEM.md §5.1 |
| D33 | Three allocation tiers — owned (default), `shared` (refcount), `managed` (GC) — chosen at the allocation site | hybrid per brief §5; cycles need GC, shared ownership needs determinism | RESOLVED-M0.3 → [`MEMORY_MODEL.md`](MEMORY_MODEL.md) §1 |
| D34 | Copy-ness is structural; `Text` is not Copy | predictable, derivable, no `derive` machinery | RESOLVED-M0.3 → MEMORY_MODEL.md §2 |
| D35 | Moves on assignment/argument/`give`; moved-from values unusable | ownership must be enforced to mean anything | RESOLVED-M0.3 → MEMORY_MODEL.md §2 |
| D36 | `&e` / `&mut e` borrows with Rust-style aliasing rules | standard, checkable aliasing model | RESOLVED-M0.3 → MEMORY_MODEL.md §3 |
| D37 | Deterministic drop at scope exit (reverse order) + `defer do … end` (LIFO, per-iteration in loops) | deterministic destruction required by brief §5 | RESOLVED-M0.3 → MEMORY_MODEL.md §5 |
| D38 | `arena do … end` regions: bulk free at block end, no escaping values | memory regions/arenas per brief §5 | RESOLVED-M0.3 → MEMORY_MODEL.md §8 |
| D39 | `unsafe` blocks and `unsafe fn`; unsafe fns callable only in unsafe context | controlled escape hatch per brief §5 | RESOLVED-M0.3 → MEMORY_MODEL.md §9 |
| D40 | Managed tier = tracing mark-and-sweep, precise roots, non-moving; nondeterministic destruction; `shared` cycles leak | cycles must be collectable; honesty about timing | RESOLVED-M0.3 → MEMORY_MODEL.md §7 |
| D41 | No implicit clone; user-defined `clone` required | avoids hidden cost and surprise aliasing | RESOLVED-M0.3 → MEMORY_MODEL.md §2 |
| D42 | Lifetimes inferred; no lifetime annotations yet (U15) | simplest complete model for now | RESOLVED-M0.3 → MEMORY_MODEL.md §4 |
| D43 | `effective = host_grant ∩ unit_policy`; a `security` block declares intent and grants nothing | brief §6B: declaration ≠ OS grant | RESOLVED-M0.4 → [`SECURITY_MODEL.md`](SECURITY_MODEL.md) §3.1 |
| D44 | Capabilities are runtime values of type `Capability[K]` — Copy handles over shared authority records | passing/delegation/revocation without a new ownership model | RESOLVED-M0.4 → SECURITY_MODEL.md §3.2 |
| D45 | Closed taxonomy of capability kinds (filesystem/network/clock/random/secret/env/process/ffi) | a closed set is auditable | RESOLVED-M0.4 → SECURITY_MODEL.md §3.2 |
| D46 | Capabilities verified at the point of use; revocation invalidates every copy immediately | no stale-authority window | RESOLVED-M0.4 → SECURITY_MODEL.md §3.3 |
| D47 | Denials must not reveal resource existence | avoid an existence oracle | RESOLVED-M0.4 → SECURITY_MODEL.md §3.4 |
| D48 | Secrets: `Secret[T]`, explicit `reveal`, zeroization on drop, never in diagnostics | least surprise + hygiene | RESOLVED-M0.4 → SECURITY_MODEL.md §5 |
| D49 | Every `foreign fn` is implicitly unsafe, unit-level only, effect `ffi.call` | no safe FFI; explicit boundary | RESOLVED-M0.4 → SECURITY_MODEL.md §8 |
| D50 | OS CSPRNG only for randomness; crypto exclusively via vetted libraries (RustCrypto) | brief §6: never invent custom cryptographic algorithms | RESOLVED-M0.4 → SECURITY_MODEL.md §6 |
| D51 | Native backend must preserve sandbox guarantees or document the gap per platform; untrusted code falls back to the VM | brief §6C honesty requirement | RESOLVED-M0.4 → SECURITY_MODEL.md §9 |
| D52 | Effect system: inferred effect sets + explicit `effect` lists; policy checked statically, grant checked at runtime | makes security-relevant operations auditable | RESOLVED-M0.4 → SECURITY_MODEL.md §4 |
| D53 | Authentication/authorization are host/library responsibilities; the language defines interfaces only | no built-in identity system in a systems language | RESOLVED-M0.4 → SECURITY_MODEL.md §7 |
| D54 | Both execution paths share the whole front end and the typed IR; they diverge only after it | brief §7 fixes both pipelines; one semantic source of truth prevents drift | RESOLVED-M0.5 → [`EXECUTION_MODEL.md`](EXECUTION_MODEL.md) §2 |
| D55 | The typed IR carries types, explicit conversions, effect sets, and ownership/move facts; `when`/`?`/`each`/`defer` are lowered before the split | the IR is the contract both backends implement | RESOLVED-M0.5 → EXECUTION_MODEL.md §3 |
| D56 | Generics are monomorphized per instantiation; `Dynamic` is the only uniform (boxed) type | no boxing for ordinary code; keeps the memory tiers meaningful | RESOLVED-M0.5 → EXECUTION_MODEL.md §3.2 |
| D57 | The VM is a stack machine with explicit frames | simplest correct Rust implementation; a register machine would change the artifact format | RESOLVED-M0.5 → EXECUTION_MODEL.md §4.2 |
| D58 | Bytecode container `.tbc` (magic, version, section table, content hash, strippable debug section); program bundle `.tprog`; version mismatches are rejected | artifact integrity and honest failure; debug info separable for reproducible builds | RESOLVED-M0.5 → EXECUTION_MODEL.md §4.1 |
| D59 | Fixed-size instruction records: 1-byte opcode + operand payload; relative branch targets; little-endian, platform-independent | position-independent code; stable encoding; the final opcode table is fixed in M4 with tests | RESOLVED-M0.5 → EXECUTION_MODEL.md §4.2 |
| D60 | Uniform 16-byte value slot: 1-byte tag + 8-byte payload + padding; small scalars inline, aggregates heap-referenced | one representation for both backends | RESOLVED-M0.5 → EXECUTION_MODEL.md §4.3 |
| D61 | Frames carry locals, evaluation-stack base, drop list, and closure environment; closures capture by environment pointer with compiler promotion when needed | closure semantics must be identical in both backends | RESOLVED-M0.5 → EXECUTION_MODEL.md §4.4 |
| D62 | Traps unwind deterministically, run pending destructors and `defer` cleanups, report a stable code + source location, and terminate the program | TideScript has no exception mechanism (M0.1 §14); checked stdlib variants are the alternative | RESOLVED-M0.5 → EXECUTION_MODEL.md §5.3 |
| D63 | Collection iteration order is deterministic: arrays/lists by index, maps/sets by insertion order | reproducibility across runs, platforms, and backends; hash order rejected | RESOLVED-M0.5 → EXECUTION_MODEL.md §5.5 |
| D64 | Strict IEEE-754 floating point (no fast-math, no contraction), checked integer arithmetic, immutable UTF-8 `Text`, Unicode-scalar `Char` | backend parity requires bit-identical numeric results | RESOLVED-M0.5 → EXECUTION_MODEL.md §5.6 |
| D65 | Ownership is enforced statically; the runtime keeps move flags in debug builds only and implements refcounts, the managed heap, arenas, drops, and secret zeroization | defense in depth where cheap; no dynamic borrow tracking | RESOLVED-M0.5 → EXECUTION_MODEL.md §6.1 |
| D66 | Capability checks happen at the point of use inside effect-performing instructions, guided by the artifact's effect tables | a check cannot be forgotten in the dispatch loop; revocation is immediate | RESOLVED-M0.5 → EXECUTION_MODEL.md §6.2 |
| D67 | Sandbox limits (fuel, deadline, memory ceiling, frame depth) are enforced by the VM at defined points and reported as `TDS-S0009`/`TDS-R0007` | runaway programs must fail in a defined way, never by crashing the host | RESOLVED-M0.5 → EXECUTION_MODEL.md §6.3 |
| D68 | The runtime exposes counters, statistics, frame inspection, and trace events for future debugger/LSP tooling | tooling must not require re-instrumenting the VM | RESOLVED-M0.5 → EXECUTION_MODEL.md §6.7 |
| D69 | Native backend targets LLVM IR first (per brief §7), keeps the typed IR backend-neutral, and ships AOT only (no JIT initially) | brief's LLVM investigation; a JIT doubles the code-generation and sandbox surface too early | RESOLVED-M0.5 → EXECUTION_MODEL.md §7.2 |
| D70 | A parity contract lists exactly what VM and native must agree on; parity is claimed only after a differential suite passes | makes parity testable instead of aspirational (brief §7) | RESOLVED-M0.5 → EXECUTION_MODEL.md §7.4 |
| D71 | Native runs under the same sandbox profile; where a platform cannot enforce a boundary natively, the CLI refuses or falls back to the VM and says so | brief §6C requires honest platform limitations | RESOLVED-M0.5 → EXECUTION_MODEL.md §7.5 |
| D72 | A `&mut` borrow taken through a `Shared[T]`/`Managed[T]` handle borrows the **target object**, not the handle; copying a handle does not create a second mutable path | removes an ambiguity in M0.3 §6 that the borrow checker must answer | RESOLVED-M0.6 → MEMORY_MODEL.md §6 |
| D73 | The absent value is spelled with the `none` keyword literal only — `Option.none` is invalid syntax, and the prelude-declared `Option`/`Result` cannot be redeclared by user source | keywords are not identifiers, so `case none;` is unrepresentable; the literal is the user-facing form | RESOLVED-M0.6 → TYPE_SYSTEM.md §7 |
| D74 | Concurrency syntax is **not** reserved and not designed for 1.0: no `spawn`/`async`/`await` keywords; the VM is single-threaded; concurrency is a post-1.0 language revision that must preserve single-threaded semantics and the sandbox model | resolves U8 before the M1 keyword freeze; reserving unused keywords costs usability for nothing | RESOLVED-M0.6 → EXECUTION_MODEL.md §5.1 |
| D75 | Lifetimes remain inferred-only; no lifetime annotations or lifetime parameters in 1.0 | resolves U15; adding them later is a grammar change, so it stays a future revision | RESOLVED-M0.6 → MEMORY_MODEL.md §4 |
| D76 | The unsafe raw-pointer API is fixed: `RawPtr[T]` (Copy, opaque) plus predeclared unsafe-only functions `addr_of(place)`, `ptr_null()`, `ptr_read(ptr)`, `ptr_write(ptr, value)`, `ptr_offset(ptr, count)`, `ptr_is_null(ptr)` | resolves U16 before the Rust unsafe layer is written | RESOLVED-M0.6 → MEMORY_MODEL.md §9 |
| D77 | `capability` stays a reserved keyword and is not adopted; capabilities use `Capability[K]` with `request`/`verify`/`revoke` | resolves U17; the runtime API is already fixed by M0.4 | RESOLVED-M0.6 → SECURITY_MODEL.md §3.2 |
| D78 | Security policy constraints stay literal-only for 1.0: `path "…"`, `host "…"`, `port N`, `amount N` | resolves U18; richer constraints need a policy grammar | RESOLVED-M0.6 → SECURITY_MODEL.md §3.1 |
| D79 | No selective item-level imports and no re-exports for 1.0; `bring` imports whole units | resolves U6; qualified access already covers the use case | RESOLVED-M0.6 → SYNTAX.md §3 |
| D80 | Identifiers remain ASCII-only; raw/multiline text literals and a `=>` token are not adopted for 1.0 | resolves U9; keeps the lexer and the keyword/token inventory closed | RESOLVED-M0.6 → SYNTAX.md §8.1 |
| D81 | Type aliases remain transparent; no opaque aliases/newtypes for 1.0 | resolves U11; opaque types interact with the memory model and are better designed with it | RESOLVED-M0.6 → SYNTAX.md §5.3 |
| D82 | No collection literal syntax for 1.0; collections are built with constructor calls | resolves U13; literal syntax would freeze collection semantics prematurely | RESOLVED-M0.6 → SYNTAX.md §6.2 |
| D83 | Optional parameters and overloading remain rejected | resolves U14; D23/D24 stand | RESOLVED-M0.6 → SYNTAX.md §5.2 |
| D84 | `match` / pattern matching is not adopted for 1.0; `match` stays reserved, and Option/Result consumption uses `?` plus stdlib helpers | resolves U12 without freezing the pattern grammar; adopting it later remains possible because the keyword is reserved | RESOLVED-M0.6 → SYNTAX.md §14 |
| D85 | The `tide` CLI surface is fixed as `build`/`run`/`check`/`test`/`fmt`/`doc`/`emit`; `tpm` handles dependencies; `tide.toml` is the manifest | promotes the M0.5 proposals to decisions so M5 can be planned against a stable surface | RESOLVED-M0.6 → EXECUTION_MODEL.md §8 |
| D86 | Syntax diagnostics get their own family, **`TDS-P` (parse)**, separate from `TDS-L` (lexical), `TDS-T` (types), `TDS-B` (ownership/borrows), `TDS-S` (security) and `TDS-R` (runtime); `COMPILER_READINESS.md` §6's `TDS-E` example is superseded by the area-named families | the M0 specification named families by *area*, not by *stage*; a parse error must not be reported under a type or borrow code, and a stable code family per area is what tooling can filter on | RESOLVED-M2 → SYNTAX.md §16 |
| D87 | An unresolved **value** identifier (a name in no enclosing scope, not imported and not predeclared) is `TDS-T0017`; it is a static semantic error, distinct from an unknown *type* (`TDS-T0001`) | the approved `TDS-T` catalog had codes for unknown types and unknown members, but not for the most common semantic error; a distinct stable code lets tooling and conformance tests name it exactly | RESOLVED-BATCH2 → TYPE_SYSTEM.md §10; IMPLEMENTED in `tds-sema` |

---

## 11. Unresolved / proposed decisions (assignment step 7)

Nothing below is in the grammar. Each item names a recommendation, per engineering rule 13.

| # | Question | Options | Recommendation | Status / target |
|---|---|---|---|---|
| U1 | `when` as expression? | statement-only vs conditional expression with mandatory `otherwise` | adopted as expression | **RESOLVED-M0.2** (D31) — [`TYPE_SYSTEM.md`](TYPE_SYSTEM.md) §5.8 |
| U2 | Default integer literal type | Int32 vs Int64; overflow policy tied to it | Int64 + checked arithmetic | **RESOLVED-M0.2** (D25, D26) |
| U3 | Option/Result construction form | qualified `Option.some(x)` vs bare `some(x)` | bare constructors, qualified forms remain valid | **RESOLVED-M0.2** (D29) |
| U4 | Omitted `fn` return type — infer or default `Void`? | explicit vs inferred | infer from `give`s; fall-off ⇒ `Void` | **RESOLVED-M0.2** — TYPE_SYSTEM.md §4 |
| U5 | Positional enum payloads | named-only vs positional | keep named-only | REJECTED (stands, D7) — revisit only if `match` demands it |
| U6 | Item-level imports & re-exports | unit-only vs selective imports vs export lists | unit-only for 1.0 | **RESOLVED-M0.6** (D79) |
| U7 | Shadowing & namespace rules | — | locals shadow; predeclared names frozen | **RESOLVED-M0.2** (D30) |
| U8 | Concurrency syntax (`spawn`, `async`, effects) | reserve nothing now vs pre-reserve | reserve nothing; concurrency is a post-1.0 revision | **RESOLVED-M0.6** (D74) — nothing reserved before the M1 keyword freeze |
| U9 | Unicode identifiers, raw/multiline text, `=>` token | — | ASCII identifiers; no raw/multiline text; no `=>` token | **RESOLVED-M0.6** (D80) |
| U10 | Implicit conversions (if any) | none vs widening | none; `as` is checked | **RESOLVED-M0.2** (D27) |
| U11 | Opaque type aliases / newtypes | transparent-only vs private representation | transparent-only for 1.0 | **RESOLVED-M0.6** (D81) |
| U12 | `match` arm syntax and tokens (`=>` vs `do`/`give`, patterns, exhaustiveness) | adopt now vs defer | defer; `match` stays reserved; `?` + stdlib helpers cover Option/Result | **RESOLVED-M0.6** (D84) — a later revision may still adopt it |
| U13 | `List`/`Map`/`Set` literal syntax | constructor calls vs literal forms | constructor calls for 1.0 | **RESOLVED-M0.6** (D82) |
| U14 | Optional parameters / overloading revisit | current rejections vs adoption | keep rejections | **RESOLVED-M0.6** (D83; D23/D24 stand) |
| U15 | Explicit lifetime annotations / lifetime parameters | inferred-only vs written lifetimes | inferred-only for 1.0 | **RESOLVED-M0.6** (D75) |
| U16 | Raw-pointer API surface for `unsafe` (exact prelude functions, `RawPtr[T]` ops) | provisional (§9) vs fixed API | fixed API | **RESOLVED-M0.6** (D76) |
| U17 | `capability` keyword surface (named capability declarations? a capability type keyword?) | keep reserved vs adopt a declaration form | keep reserved; not adopted | **RESOLVED-M0.6** (D77) |
| U18 | Policy language beyond literal constraints (wildcards, port ranges, time-bounded grants, delegation syntax) | literals only vs richer constraints | literal-only for 1.0 | **RESOLVED-M0.6** (D78) |
| U19 | Bytecode opcode table and exact `.tbc` byte layout | — | fixed in M4 with the VM and its tests; M0.5 fixes the encoding rules only (D58/D59) | OPEN → M4 |
| U20 | `rtlib` API shape (native/VM shared runtime library) | — | fixed in M4/M6; M0.5 fixes its responsibilities | OPEN → M4/M6 |
| U21 | Tail-call optimization / deep-recursion handling | no TCO in v1 vs guaranteed TCO | keep frame growth + depth limit for v1; revisit if the depth limit bites in practice | OPEN → M4 (perf review) |
| U22 | Are unit-level items order-dependent? | declarations visible only after their textual position vs whole-unit scope | whole-unit scope is the conservative implementation choice, but the M0 documents never fixed it; unit-level **constant** initializer ordering is separately fixed in TYPE_SYSTEM.md §5.10 | OPEN → M3 |

---

## 12. What this document does NOT specify

Honest boundaries of M0.1 — these live in later M0 stages and do **not** exist yet:

- Type rules, inference, generics checking, conversions, `Option`/`Result` semantics → **M0.2**, now specified in [`TYPE_SYSTEM.md`](TYPE_SYSTEM.md) (design only — nothing is enforced yet).
- Ownership, borrowing, lifetimes, managed memory, `unsafe`, destruction → **M0.3**, now specified in [`MEMORY_MODEL.md`](MEMORY_MODEL.md) (design only — no borrow checker, collector, or drop machinery exists).
- Capability granting/verification, effect system, sandboxing, FFI security → **M0.4**, now specified in [`SECURITY_MODEL.md`](SECURITY_MODEL.md) (design only — no capability checker, effect checker, sandbox, or secret store exists).
- Bytecode, VM behavior, runtime duties, native backend → **M0.5**, now specified in [`EXECUTION_MODEL.md`](EXECUTION_MODEL.md) (design only — no compiler, bytecode, VM, runtime, or native backend exists).
- Any running compiler, any executed program, any editor feature → **M1+**, gated on M0.6 review approval.

---

## 13. Generics (M0.1 syntax surface)

- Declaration: `record Box[T] do … end`, `enum Option[T] do … end`, `fn pick[T, U](a: T, b: U) -> T do … end` — type parameters are square-bracketed, comma-separated identifiers (D9). Angle brackets are not part of the language (enforced by `invalid_generic_angle_brackets.tds`).
- Application: type positions take `type_args` — `Box[Int32]`, `Map[Text, List[Int32]]`, `Result[Bool, Text]`. Expression positions admit the same shape via index suffix: `Box[Int32](value: 7)`, `map_pair[Int32, Text](…)`. Grammar alone cannot distinguish `a[i, j]` (multi-index) from `f[T, U]` (type application); the split is an M0.2 typing decision.
- Bounds/constraints (`where` clauses, trait bounds): **not adopted** for 1.0 — they depend on `trait` (reserved). Listed as future grammar surface; no tokens reserved beyond `trait`/`impl` themselves.
- Variance, phantom parameters, defaults for type parameters: **deferred to M0.2/M0.6**.

## 14. Error-handling syntax (M0.1 surface)

TideScript has no exceptions and no `try`/`catch`/`throw` in M0.1. The error-handling surface is value-based, per the brief's Option/Result requirements:

- `Option[T]` — presence/absence. Absent value: the `none` literal keyword (D13). Present value: `Option.some(x)` (qualified constructor; form revisited at M0.2, U3). The qualified spelling `Option.none` is **not** valid syntax: `none` is a keyword literal, and the prelude-declared type's variant cannot be written with `case none;` by user source (M0.6 review finding).
- `Result[T, E]` — success/failure with an error payload; type position only in M0.1 (construction forms are an M0.2 decision, U3).
- `expr?` — postfix propagation operator, grammar-reserved now so M0.2 cannot reshape postfix syntax. Its exact behavior on `none`/error (return, halt, convert) is an **M0.2** semantic decision.
- `match` on enum/Option/Result variants — **reserved keyword, no production** (enforced by `invalid_match_reserved.tds`). Pattern matching is **not adopted** for 1.0 (D84): Option/Result are consumed with `?` plus stdlib helpers; the keyword stays reserved so user code cannot depend on it, and a later language revision may still adopt it.
- No panics/aborts exist in the grammar. Unrecoverable runtime failure is a **trap** (M0.5, D62): it unwinds deterministically, reports a stable code, and terminates the program — it is not a user-visible language construct, so no new keyword is needed.

Where EBNF cannot express the restrictions: `?` is only meaningful on `Option`/`Result`-typed expressions; `none`'s type is polymorphic; both are typing rules (M0.2), not grammar rules.

## 15. Semicolons and punctuation (lexical summary)

- `;` terminates: unit, bring, const/var (all scopes), type alias, enum variant, field, and every simple statement. It is **required** — no optional-semicolons rule exists.
- Block forms (`fn`, `record`, `enum`, `security`, `do`, `when`/`otherwise`, `while`, `loop`, `for`, `each`, `unsafe`) are closed by `end` and take **no** terminating `;`.
- Punctuation inventory: `; , . ( ) [ ] : := = ->` plus operators (§6.1). Every symbol has exactly one lexical meaning; maximal munch resolves multi-character tokens (`:=`, `..=`, `->`, …).
- Whitespace and comments are token separators only — never significant beyond that; there is no indentation sensitivity.

---

## 16. Diagnostic families (normative)

Every diagnostic TideScript emits belongs to exactly one family. The family is
part of the code: `TDS-<letter><NNNN>`.

| Family | Area | Emitted by | Status |
|---|---|---|---|
| `TDS-L` | lexical — tokens, literals, comments | `tds-lexer` | IMPLEMENTED (M1), TESTED |
| `TDS-P` | syntactic — grammar productions | `tds-parser` | IMPLEMENTED (M2), TESTED |
| `TDS-T` | types — inference, assignability, generics | `tds-sema` | foundational subset IMPLEMENTED (Batch 2), TESTED; full checker DEFERRED |
| `TDS-B` | ownership and borrows — moves, `&`/`&mut`, `defer` | `tds-check` | APPROVED (M0.3), not implemented |
| `TDS-S` | security — capabilities, policies, secrets | `tds-check` / runtime | APPROVED (M0.4), not implemented |
| `TDS-R` | runtime — traps, sandbox limits, execution faults | VM / native backend | APPROVED (M0.5), not implemented |

A code's **condition** is stable: the wording of the message may change, the
meaning may not. A code is never reused for a different condition, and a
condition never silently changes codes.

> **Note (D86).** `COMPILER_READINESS.md` §6 gave `TDS-E` as an *example* of a
> diagnostic code. The M0 specification named families by area (`T`, `B`, `S`,
> `R`), so the parser takes `TDS-P` for **p**arse rather than joining the
> `TDS-E` example. The example was illustrative; the area-named families are
> normative.

### 16.1 The `TDS-L` catalog (M1)

Emitted by the lexer, before any parsing happens.

| Code | Condition |
|---|---|
| `TDS-L0001` | A character that cannot begin any token. |
| `TDS-L0002` | A text literal that is not terminated before the end of the line. |
| `TDS-L0003` | A character literal that is malformed or not terminated. |
| `TDS-L0004` | An escape sequence the language does not define. |
| `TDS-L0005` | A malformed numeric literal — missing digits, a bad exponent, a trailing `.`. |
| `TDS-L0006` | A misplaced `_` digit separator. |
| `TDS-L0007` | A malformed `\u{…}` escape. |
| `TDS-L0008` | A block comment that is never closed. |
| `TDS-L0009` | A digit that is not valid for the literal's radix. |

### 16.2 The `TDS-P` catalog (M2)

These are the codes the Rust parser emits. Every one of them is exercised by
the Rust test suite (`compiler/crates/tds-parser/tests/`).

| Code | Condition |
|---|---|
| `TDS-P0001` | A token appears where the grammar cannot accept it — an assignment used as an expression, angle-bracket type parameters, a stray `otherwise` after a closed `when` chain, a missing operand after `&` or `managed`/`shared`, a missing name after `unsafe fn`. |
| `TDS-P0002` | A required token is missing — `;`, `end`, `:`, `)`, `]`, `,`, a `do`, an `otherwise`. |
| `TDS-P0003` | A keyword is used where an identifier is required — including the reserved keywords `match`, `trait`, `impl`, `self`, `capability`. |
| `TDS-P0004` | The left-hand side of an assignment is not assignable — it must be a binding, a field, or an element access (D1). |
| `TDS-P0005` | A non-associative operator was chained — comparison or range (`a < b < c`, `a..b..c`) (D4). |
| `TDS-P0006` | A declaration is not permitted in this position — `const` in a record body (D20), `foreign fn` inside a record (D49), an untyped unit-level binding (D2), `open` before something that cannot be exported. |
| `TDS-P0007` | A literal was required but something else was found — a capability parameter value that is not a literal (D78) — or a literal is syntactically invalid (`()` as a type). |

### 16.3 Recovery rules (M2)

One parse reports **every** syntax error in the file, not just the first
(`COMPILER_READINESS.md` §5). Recovery is therefore part of the specification:

- A **missing** `;` is *inserted*: the statement is closed at the point the
  `;` should have been, and parsing continues with the next token. This is
  what lets the parser find the next error instead of swallowing the next
  statement.
- Recovery resynchronizes at statement boundaries (`;`) and item boundaries
  (an item keyword).
- Recovery **never consumes a block closer** — `end`, `otherwise`, and `case`
  are load-bearing under D3's single-`end` rule, so an `end` in the wrong
  place must be reported, not skipped.
- The parsed tree keeps the parts that were read successfully: a file with
  errors still yields a `Unit` with the items that parsed.
