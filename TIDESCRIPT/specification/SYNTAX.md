# TIDESCRIPT — Syntax Specification (M0.1)

| | |
|---|---|
| **Status** | APPROVED (design) — nothing here is implemented yet |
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
| `loop` `while` `for` `in` | iteration (`in` doubles as the membership operator in expressions) |
| `stop` `next` | leave loop early / advance to next iteration |
| `and` `or` `not` | logical operators (word-form only) |
| `true` `false` `none` | boolean literals; `none` is the absent-value literal (§9.4) |
| `as` | explicit type conversion in expressions; alias in `bring … as` |
| `record` `enum` `case` | user-defined product types, sum types, and their variants |
| `type` | type alias declaration |
| `open` | visibility modifier: item is visible outside its unit |
| `security` `default` `allow` `deny` | capability declaration block |
| `unsafe` | opens an unsafe block (semantics: M0.3) |

**RESERVED-M0.1** (keyword locked, **no grammar production yet** — using one of these as an identifier is a syntax error, and no code can depend on their eventual meaning):

| Keyword | Reserved for | Owner milestone |
|---|---|---|
| `match` | pattern matching on enums/Option/Result | M0.2 |
| `trait` `impl` | polymorphism / shared behavior | M0.2 |
| `managed` | managed (GC'd) allocation sites | M0.3 |
| `defer` | deterministic scoped cleanup | M0.3 |
| `self` | explicit receiver, should one ever be required | M0.2/M0.3 |
| `capability` `effect` | first-class capabilities and the effect system | M0.4 |

Count: **33 active keywords, 8 reserved.** Type names (`Text`, `Int32`, `Option`, `List`, …) are **not** keywords — they are predeclared identifiers resolved by the type checker (§9.6). This keeps the keyword registry small and stable.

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
- Item-level selective imports (`bring core.console.print;`) are **PROPOSED**, not in the grammar. M0.1 imports units only; qualified access suffices.
- Re-exports are **DEFERRED** (M0.2 module semantics).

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

### 5.2 Functions

**APPROVED** (from the sample): `fn name(param: Type, …) -> Type do … end`. The return-type annotation is optional in the grammar; when omitted, the return type is inferred or `Void` (M0.2 decides the exact rule — see §12 open questions).

- Parameters are immutable bindings by default; mutability of parameters is an M0.3 (memory model) decision.
- A function's last statement need not be `give`; falling off the end is a typing question (M0.2). `give;` (no expression) is legal grammar-wise and will mean "return the `Void` value" once M0.2 fixes Void's value semantics.
- No `main` magic at the grammar level. Convention: the entry point is `fn main` in unit `app.main`; enforcement arrives with the compiler (M1+).

### 5.3 Type aliases

```tds
type Meters = Float64;            // RESOLVED-M0.1
open type UserId = UInt64;
```

Note the deliberate split: type aliases use `=`; value bindings use `:=`. Aliases are transparent; whether they also allow opaque (`newtype`) wrappers is an M0.2 decision.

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

- Fields require a type annotation. A field **without** an initializer must be supplied at construction; a field **with** an initializer (default) may be omitted:

  ```tds
  record Settings do
      const name: Text;
      var retries: Int32 := 3;
  end

  var s := Settings(name: "db");          // retries defaults to 3
  var s2 := Settings(name: "db", retries: 5);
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

var unit_circle := Shape.Circle(radius: 1.0);   // qualified variant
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
| `()` | the unit literal — the **value** of type `Void` |
| `(A, B)` in type position | tuple type; `(T,)` is a 1-tuple type; `()` is **not** a type — the unit type is spelled `Void` |
| `t.0` `t.1` … | tuple element access (`.` + integer is reserved for tuple positions; `a.b` remains member access) |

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
| iteration | `for ident in e do … end` | RESOLVED-M0.1 |
| block | `do … end` | RESOLVED-M0.1 (plain scoped block) |
| unsafe | `unsafe do … end` | RESERVED-M0.1 (semantics M0.3) |

**Assignment is not an expression.** `x = y` is a statement with no value. This makes `when x = y do` (accidental assignment in a condition) a *syntax* error instead of a bug class. The cost is that idioms like `while (line = read()) …` cannot be written; TideScript accepts that trade.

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

Rationale: the alternative (each `when` carrying its own `end`) produces `end end end` pyramids and ambiguous recovery. The chain is right-recursive in the grammar (`when_clause`), so the terminator is unambiguous. **`when` is a statement in M0.1.** A `when` *expression* (e.g. `var m := when flag do 1 otherwise 0 end;`) is **PROPOSED** and deliberately excluded — see §12.

---

## 8. Lexical rules

### 8.1 Identifiers

`[A-Za-z_][A-Za-z0-9_]*` — ASCII in M0.1. Unicode identifiers are **DEFERRED** (M0.6 review; requires an XID-based rule and normalization policy). Raw identifiers (`r#type`) are not provided; if a name collides with a keyword, pick another name.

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
- Raw strings / multiline strings are **DEFERRED** (M0.6).

### 8.6 Predeclared identifiers (not keywords)

`Void` `Bool` `Text` `Char` `Int8`…`Int64` `UInt8`…`UInt64` `Float32` `Float64` `Dynamic` `Option` `Result` `Array` `List` `Map` `Set` — resolved by the type checker from an implicit prelude (no `bring` needed, matching the approved sample which uses `Text`/`Int32` bare). Whether user code may shadow these is an **M0.2** namespace decision. `Tuple` from the brief's type list is realized as the `(A, B)` type syntax rather than a name.

### 8.7 Security declaration syntax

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
| `control_flow.tds` | `for`+range, `while`, `loop`/`stop`, `next`, `when` chains (single `end`), block statement |
| `records_enums.tds` | records with fields/defaults/methods, labeled construction, enums with named payloads, qualified variants |
| `generics_options.tds` | generic record + generic functions, `fn` types, tuples, `?` propagation, `none`, `Option.some` |
| `security.tds` | `security` block, `default deny`, parameterized `allow`/`deny` |
| `modules.tds` | `bring` with alias, `open` visibility, type alias, doc comments, top-level `open const` |

Verification is mechanical, not rhetorical: [`/tests/grammar`](../tests/grammar) contains a throwaway validation harness (a hand-written tokenizer + recursive-descent parser mirroring `GRAMMAR.ebnf`, written in Python) plus negative cases that **must fail** (missing `end`, chained comparison, reserved-keyword misuse, malformed float). Run:

```
python3 tests/grammar/check_grammar.py
```

**What this harness is:** a grammar validation tool for the specification documents, used until the real Rust lexer/parser exists. **What it is not:** the TideScript compiler, a type checker, or any form of execution. No program is run, no output produced, no semantics tested. It will be deleted or archived when M1/M2 supersede it.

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

---

## 11. Unresolved / proposed decisions (assignment step 7)

Nothing below is in the grammar. Each item names a recommendation, per engineering rule 13.

| # | Question | Options | Recommendation | Target |
|---|---|---|---|---|
| U1 | `when` as expression? | (a) stay statement-only; (b) add `when`-expression with mandatory `otherwise`, statement form keeps priority in statement position | (b) in M0.2, once branch-typing rules exist | M0.2 |
| U2 | Default integer literal type | Int32 (Rust-like, cache-friendly) vs Int64 (range safety); overflow behavior tied to it | Int64 default + mandatory overflow policy per op, decided with arithmetic semantics | M0.2 |
| U3 | `some` construction form | `Option.some(x)` (qualified, consistent with D7) vs bare `some(x)` predeclared function | qualified now; revisit with prelude design | M0.2 |
| U4 | Return type omitted from `fn` — infer or default `Void`? | explicitness vs convenience | infer; require `-> Void` or `give;` for no-value returns | M0.2 |
| U5 | Positional enum payloads | named-only (current) vs allow `case Pair(Int32, Text);` | keep named-only unless match design demands positional | M0.2 |
| U6 | Item-level imports & re-exports | unit-only imports (current) vs `bring … from …` vs export lists | decide with module visibility semantics | M0.2 |
| U7 | Shadowing & namespace rules (prelude shadowing, cross-unit names) | — | spell out with M0.2 name resolution | M0.2 |
| U8 | Concurrency syntax (`spawn`, `async`, effects for it) | reserve nothing now vs pre-reserve | **decide before the M1 keyword freeze**; adding keywords after code exists breaks code | M0.6 gate |
| U9 | Unicode identifiers, raw strings, multiline text, `=>` match-arm token | — | M0.6 review with M0.2 pattern-matching design | M0.6 |
| U10 | Implicit conversions (if any) | none vs e.g. `Int32 → Int64` widening | prefer none; require `as`; revisit with numeric tower | M0.2 |
| U11 | Opaque type aliases / newtypes | transparent-only (current) vs `type X is private …` | defer; note API-hiding need | M0.2 |

---

## 12. What this document does NOT specify

Honest boundaries of M0.1 — these live in later M0 stages and do **not** exist yet:

- Type rules, inference, generics checking, conversions, `Option`/`Result` semantics → **M0.2** (`TYPE_SYSTEM.md`, not yet written).
- Ownership, borrowing, lifetimes, managed memory, `unsafe`, destruction → **M0.3** (`MEMORY_MODEL.md`, not yet written).
- Capability granting/verification, effect system, sandboxing, FFI security → **M0.4** (`SECURITY_MODEL.md`, not yet written).
- Bytecode, VM behavior, native backend → **M0.5** (`EXECUTION_MODEL.md`, not yet written).
- Any running compiler, any executed program, any editor feature → **M1+**, gated on M0.6 review approval.
