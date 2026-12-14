//! Symbol tables and scopes.
//!
//! The semantic analyser keeps a stack of scopes. Scope 0 is the **unit
//! scope** (unit-level items, imports and the predeclared names); every
//! function, block, `when` branch, loop body and `each`/`for` body pushes a
//! fresh scope (M0.2 §9).
//!
//! Shadowing rules are the approved ones (D30):
//!
//! * a local binding may shadow an outer binding of any user name — the
//!   innermost declaration wins;
//! * the **predeclared** names (primitive types, `Array`, `Option`, `Result`,
//!   `Dynamic`, `Capability`, `Secret`, `RawPtr`, and the constructors
//!   `some`/`ok`/`err`) may not be shadowed — `TDS-T0013`;
//! * a name declared twice in the *same* scope is an error — `TDS-T0014`.

use std::collections::HashMap;

use tds_lexer::Span;

use crate::types::Type;

/// What kind of scope a frame is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ScopeKind {
    /// The unit scope: unit-level items and imports.
    Unit,
    /// A function body (parameters live here).
    Function,
    /// A nested block or branch body.
    Block,
}

/// A declared field of a record or an enum variant payload.
#[derive(Clone, Debug, PartialEq)]
pub struct FieldInfo {
    pub name: String,
    pub ty: Type,
    /// Bare fields are immutable forever; only `var` fields are mutable (D20).
    pub mutable: bool,
    /// Whether the field has a default initializer and may be omitted.
    pub has_default: bool,
    pub span: Span,
}

/// A declared parameter.
#[derive(Clone, Debug, PartialEq)]
pub struct ParamInfo {
    pub name: String,
    pub ty: Type,
    pub span: Span,
}

/// The signature of a function, method or builtin.
#[derive(Clone, Debug, PartialEq)]
pub struct FunctionSignature {
    pub name: String,
    pub params: Vec<ParamInfo>,
    /// The return type. `Void` when the declaration omits `-> T` and the
    /// inferred type is `Void`.
    pub ret: Type,
    /// Whether the declaration wrote an explicit `-> T`.
    pub explicit_return: bool,
    /// The generic parameter names, if any.
    pub type_params: Vec<String>,
    /// True when the function accepts additional trailing arguments beyond
    /// its declared parameters (the capability `request` function takes a
    /// variable number of constraints).
    pub variadic: bool,
    pub span: Span,
}

impl FunctionSignature {
    /// True when the function is generic.
    pub fn is_generic(&self) -> bool {
        !self.type_params.is_empty()
    }
}

/// A record declaration.
#[derive(Clone, Debug, PartialEq)]
pub struct RecordInfo {
    pub name: String,
    /// The owning unit, e.g. `app.shapes` — part of the nominal identity.
    pub unit: String,
    pub type_params: Vec<String>,
    pub fields: Vec<FieldInfo>,
    pub methods: Vec<FunctionSignature>,
    pub span: Span,
}

/// A declared enum variant.
#[derive(Clone, Debug, PartialEq)]
pub struct VariantInfo {
    pub name: String,
    pub payload: Vec<FieldInfo>,
    pub span: Span,
}

/// An enum declaration.
#[derive(Clone, Debug, PartialEq)]
pub struct EnumInfo {
    pub name: String,
    pub unit: String,
    pub type_params: Vec<String>,
    pub variants: Vec<VariantInfo>,
    pub span: Span,
}

/// The declaration behind a type name.
#[derive(Clone, Debug, PartialEq)]
pub enum TypeDecl {
    /// A user-declared record.
    Record(RecordInfo),
    /// A user-declared enum.
    Enum(EnumInfo),
    /// A predeclared type: a primitive (`Int32`) or a predeclared generic
    /// (`Array[T]`, `Option[T]`, …). `arity` is the number of type arguments.
    Predeclared { name: String, arity: usize },
    /// A generic type parameter (`T`).
    TypeParam(String),
}

/// A value binding: a variable or a constant.
#[derive(Clone, Debug, PartialEq)]
pub struct ValueSymbol {
    pub ty: Type,
    /// `true` for `var`, `false` for `const`.
    pub mutable: bool,
    pub span: Span,
    /// Declaration order within the unit — used by the rule that a unit-level
    /// constant may only reference *previously declared* unit-level constants
    /// (M0.2 §5.10).
    pub decl_order: usize,
    /// Whether this binding is a constant (`const`) rather than a `var`.
    pub constant: bool,
}

/// An imported unit — a namespace of members.
#[derive(Clone, Debug, PartialEq)]
pub struct UnitSymbol {
    /// The imported path, e.g. `core.console`.
    pub path: String,
    /// The name the unit is bound to in this scope (`console`, or the alias).
    pub local_name: String,
    /// The declared members of the unit, when they are known.
    pub members: Vec<FunctionSignature>,
    /// True when the unit's member surface is not specified yet, so member
    /// lookups are deferred rather than rejected.
    pub opaque: bool,
    pub span: Span,
}

/// A name in a scope.
#[derive(Clone, Debug, PartialEq)]
pub enum Symbol {
    /// A variable or constant.
    Value(ValueSymbol),
    /// A function.
    Function(FunctionSignature),
    /// A type name.
    Type(TypeDecl),
    /// An imported unit (namespace).
    Unit(UnitSymbol),
}

/// One scope frame.
#[derive(Clone, Debug)]
pub struct Scope {
    kind: ScopeKind,
    symbols: HashMap<String, Symbol>,
}

impl Scope {
    fn new(kind: ScopeKind) -> Self {
        Scope {
            kind,
            symbols: HashMap::new(),
        }
    }
}

/// The stack of scopes.
#[derive(Clone, Debug)]
pub struct SymbolTable {
    scopes: Vec<Scope>,
}

impl SymbolTable {
    /// A table with only the unit scope.
    pub fn new() -> Self {
        SymbolTable {
            scopes: vec![Scope::new(ScopeKind::Unit)],
        }
    }

    /// Push a fresh scope.
    pub fn push_scope(&mut self, kind: ScopeKind) {
        self.scopes.push(Scope::new(kind));
    }

    /// Pop the innermost scope.
    pub fn pop_scope(&mut self) {
        if self.scopes.len() > 1 {
            self.scopes.pop();
        }
    }

    /// The kind of the innermost scope.
    pub fn current_kind(&self) -> ScopeKind {
        self.scopes
            .last()
            .map(|scope| scope.kind)
            .unwrap_or(ScopeKind::Unit)
    }

    /// Declare a name in the innermost scope.
    ///
    /// Returns the previous binding **in the same scope** if there was one —
    /// that is the duplicate-definition case (`TDS-T0014`). A binding in an
    /// outer scope is *shadowing*, which is allowed and returns `None`.
    pub fn declare(&mut self, name: &str, symbol: Symbol) -> Option<Symbol> {
        self.scopes
            .last_mut()
            .expect("the unit scope is never popped")
            .symbols
            .insert(name.to_string(), symbol)
    }

    /// Look a name up in the innermost scope only.
    pub fn lookup_local(&self, name: &str) -> Option<&Symbol> {
        self.scopes.last().and_then(|scope| scope.symbols.get(name))
    }

    /// Look a name up, from the innermost scope outwards.
    pub fn lookup(&self, name: &str) -> Option<&Symbol> {
        self.scopes.iter().rev().find_map(|scope| scope.symbols.get(name))
    }

    /// The number of scope frames.
    pub fn depth(&self) -> usize {
        self.scopes.len()
    }
}

impl Default for SymbolTable {
    fn default() -> Self {
        SymbolTable::new()
    }
}
