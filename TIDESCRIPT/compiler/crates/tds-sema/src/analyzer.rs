//! The semantic analyser — name resolution and foundational type checking.
//!
//! This is the M0.2 type system ([`specification/TYPE_SYSTEM.md`](../../specification/TYPE_SYSTEM.md))
//! turned into code. It answers three questions about a program:
//!
//! 1. **Does every name mean something?** — unit-level items, imports,
//!    parameters, locals, fields and predeclared names are entered into a
//!    scope stack; every identifier is resolved against it.
//! 2. **Do the types line up?** — initializers, assignments, arguments,
//!    returns, conditions and operator operands are checked against the
//!    approved compatibility rules.
//! 3. **May this place be written to?** — the mutability rule of D32 (root
//!    `var` **and** per-field `var`).
//!
//! ## What this analyser deliberately does not do
//!
//! * **It does not own the whole `TDS-T` catalog.** `TDS-T0001`…`TDS-T0017`
//!   are implemented; the ownership (`TDS-B`), security (`TDS-S`) and runtime
//!   (`TDS-R`) families belong to checkers that do not exist yet.
//! * **It does not check generics.** A generic instantiation is *deferred*:
//!   the analyser reports the type as unknown instead of guessing.
//! * **It does not check the memory model.** Borrows are typed as `&T` /
//!   `&mut T`, but moves, lifetimes and aliasing are not checked.
//! * **It does not check effects or capabilities.** An effect-scoped
//!   operation (`filesystem.read_text(…)`) is not modelled.
//! * **It does not resolve cross-unit imports.** A `bring` of a unit this
//!   compiler does not know binds an opaque namespace.
//!
//! When a construct belongs to one of those deferred areas, the analyser
//! returns [`Type::Unknown`] and **skips** the rules that would need the
//! missing information. It never invents a type to keep a rule running, and
//! it never reports an error it cannot justify.

use std::collections::HashMap;

use tds_ast::*;
use tds_lexer::Span;

use crate::builtins;
use crate::diagnostic::{SemanticDiagnostic, SemanticErrorCode};
use crate::symbols::{
    EnumInfo, FieldInfo, FunctionSignature, RecordInfo, ScopeKind, Symbol, SymbolTable,
    TypeDecl, UnitSymbol, ValueSymbol, VariantInfo,
};
use crate::types::{
    compatible, float_literal_fits, integer_literal_fits, parse_float_literal, parse_int_literal,
    Primitive, Type,
};

/// The result of analysing one unit.
#[derive(Clone, Debug, Default)]
pub struct AnalysisResult {
    /// Every semantic error found, in source order.
    pub diagnostics: Vec<SemanticDiagnostic>,
}

impl AnalysisResult {
    /// True when the unit passed every implemented semantic rule.
    pub fn is_ok(&self) -> bool {
        self.diagnostics.is_empty()
    }
}

/// The analyser.
pub struct Analyzer<'a> {
    unit: &'a Unit,
    /// The unit's path, e.g. `app.main` — part of a nominal type identity.
    unit_name: String,
    symbols: SymbolTable,
    diagnostics: Vec<SemanticDiagnostic>,
    /// Records by `"unit.name"`.
    records: HashMap<String, RecordInfo>,
    /// Enums by `"unit.name"`.
    enums: HashMap<String, EnumInfo>,
    /// Type aliases by name.
    aliases: HashMap<String, (TypeExpr, Span)>,
    /// Unit-level constants by name, with their declaration order.
    unit_consts: HashMap<String, usize>,
    /// The declaration counter, used for the "previously declared" rule.
    decl_counter: usize,
    /// The explicit return type of the function being checked.
    current_return: Option<Type>,
    /// The `give` expression types collected in the current function.
    give_types: Vec<Type>,
    /// The spans of those `give` expressions, in the same order.
    give_spans: Vec<Span>,
    /// The declaration order of the unit-level constant being checked, if any.
    const_order_limit: Option<usize>,
    /// How deep alias resolution has gone, as a cycle guard.
    alias_depth: usize,
    /// Generic parameters currently in scope while resolving a signature.
    active_type_params: Vec<String>,
    /// Depth of contexts where an unresolved identifier is a namespace or a
    /// deferred capability token, not an erroneous free variable.
    suppress_unknown_ident: usize,
}

impl<'a> Analyzer<'a> {
    /// Build an analyser for a unit.
    pub fn new(unit: &'a Unit) -> Self {
        let unit_name = unit
            .path
            .iter()
            .map(|segment| segment.name.as_str())
            .collect::<Vec<_>>()
            .join(".");
        Analyzer {
            unit,
            unit_name,
            symbols: SymbolTable::new(),
            diagnostics: Vec::new(),
            records: HashMap::new(),
            enums: HashMap::new(),
            aliases: HashMap::new(),
            unit_consts: HashMap::new(),
            decl_counter: 0,
            current_return: None,
            give_types: Vec::new(),
            give_spans: Vec::new(),
            const_order_limit: None,
            alias_depth: 0,
            active_type_params: Vec::new(),
            suppress_unknown_ident: 0,
        }
    }

    /// Analyse the unit.
    pub fn run(mut self) -> AnalysisResult {
        self.install_predeclared();
        self.collect_imports();
        self.collect_items();
        self.check_items();
        AnalysisResult {
            diagnostics: self.diagnostics,
        }
    }

    // ----------------------------------------------------------------------
    // diagnostics
    // ----------------------------------------------------------------------

    fn error(&mut self, code: SemanticErrorCode, message: impl Into<String>, span: Span) {
        let message = message.into();
        if self
            .diagnostics
            .iter()
            .any(|d| d.code == code.code() && d.span == span && d.message == message)
        {
            return;
        }
        self.diagnostics
            .push(SemanticDiagnostic::error(code, message, span));
    }

    fn error_with_help(
        &mut self,
        code: SemanticErrorCode,
        message: impl Into<String>,
        span: Span,
        help: impl Into<String>,
    ) {
        let message = message.into();
        if self
            .diagnostics
            .iter()
            .any(|d| d.code == code.code() && d.span == span && d.message == message)
        {
            return;
        }
        self.diagnostics
            .push(SemanticDiagnostic::error(code, message, span).with_help(help));
    }

    // ----------------------------------------------------------------------
    // phase 1: populate the scopes
    // ----------------------------------------------------------------------

    fn install_predeclared(&mut self) {
        for (name, decl) in builtins::predeclared_types() {
            self.symbols.declare(&name, Symbol::Type(decl));
        }
        for signature in builtins::predeclared_functions() {
            let name = signature.name.clone();
            self.symbols.declare(&name, Symbol::Function(signature));
        }
    }

    fn collect_imports(&mut self) {
        for import in &self.unit.imports {
            let path = import
                .path
                .iter()
                .map(|segment| segment.name.as_str())
                .collect::<Vec<_>>()
                .join(".");
            let local_name = match &import.alias {
                Some(alias) => alias.name.clone(),
                None => import
                    .path
                    .last()
                    .map(|segment| segment.name.clone())
                    .unwrap_or_else(|| path.clone()),
            };

            let (members, opaque) = match builtins::find_builtin_unit(&path) {
                Some(unit) => (unit.members.clone(), false),
                None => (Vec::new(), true),
            };

            let symbol = Symbol::Unit(UnitSymbol {
                path,
                local_name: local_name.clone(),
                members,
                opaque,
                span: import.span,
            });

            if let Some(previous) = self.symbols.declare(&local_name, symbol) {
                let previous_span = symbol_span(&previous);
                self.error_with_help(
                    SemanticErrorCode::DuplicateDefinition,
                    format!("`{}` is imported twice in this unit", local_name),
                    import.span,
                    format!("the first import is at line {}", previous_span.start.line),
                );
            }
        }
    }

    /// Register every unit-level item, so that names resolve regardless of
    /// declaration order.
    ///
    /// The M0 documents do not fix whether unit-level items are order
    /// dependent (see the open question recorded in `specification/SYNTAX.md`
    /// §11). This implementation makes them **order independent**, which is
    /// the behaviour the M0.2 examples assume; unit-level *constant*
    /// initializers keep their own explicit rule (M0.2 §5.10: a constant may
    /// only reference *previously declared* unit-level constants).
    fn collect_items(&mut self) {
        // Types first: a value may mention a type declared later in the file.
        for item in &self.unit.items {
            match item {
                Item::Record(decl) => {
                    let key = format!("{}.{}", self.unit_name, decl.name.name);
                    let info = self.with_type_params(&decl.type_params, |s| s.record_info(decl));
                    self.records.insert(key, info.clone());
                    self.declare_type_symbol(&decl.name, TypeDecl::Record(info));
                }
                Item::Enum(decl) => {
                    let key = format!("{}.{}", self.unit_name, decl.name.name);
                    let info = self.with_type_params(&decl.type_params, |s| s.enum_info(decl));
                    self.enums.insert(key, info.clone());
                    self.declare_type_symbol(&decl.name, TypeDecl::Enum(info));
                }
                Item::TypeAlias(decl) => {
                    self.aliases
                        .insert(decl.name.name.clone(), (decl.target.clone(), decl.span));
                    self.symbols.declare(
                        &decl.name.name,
                        Symbol::Type(TypeDecl::TypeParam(decl.name.name.clone())),
                    );
                }
                _ => {}
            }
        }

        // Functions next: their signatures may be referenced by any body.
        for item in &self.unit.items {
            match item {
                Item::Fn(decl) => {
                    let signature = self.with_type_params(&decl.type_params, |s| {
                        s.function_signature(decl, &decl.name.name)
                    });
                    self.declare_function(&decl.name, signature);
                }
                Item::Foreign(decl) => {
                    let signature = FunctionSignature {
                        name: decl.name.name.clone(),
                        params: decl
                            .params
                            .iter()
                            .map(|param| crate::symbols::ParamInfo {
                                name: param.name.name.clone(),
                                ty: self.resolve_type(&param.ty),
                                span: param.name.span,
                            })
                            .collect(),
                        ret: match &decl.return_type {
                            Some(ty) => self.resolve_type(ty),
                            None => Type::Primitive(Primitive::Void),
                        },
                        explicit_return: decl.return_type.is_some(),
                        type_params: Vec::new(),
                        variadic: false,
                        span: decl.name.span,
                    };
                    self.declare_function(&decl.name, signature);
                }
                _ => {}
            }
        }

        // Finally the unit-level values.
        for item in &self.unit.items {
            match item {
                Item::Const(decl) => {
                    let ty = self.resolve_type(&decl.ty);
                    let order = self.next_decl_order();
                    self.unit_consts.insert(decl.name.name.clone(), order);
                    let symbol = Symbol::Value(ValueSymbol {
                        ty,
                        mutable: false,
                        constant: true,
                        span: decl.name.span,
                        decl_order: order,
                    });
                    self.declare_value(&decl.name, symbol);
                }
                Item::Var(decl) => {
                    let ty = self.resolve_type(&decl.ty);
                    let order = self.next_decl_order();
                    let symbol = Symbol::Value(ValueSymbol {
                        ty,
                        mutable: true,
                        constant: false,
                        span: decl.name.span,
                        decl_order: order,
                    });
                    self.declare_value(&decl.name, symbol);
                }
                _ => {}
            }
        }
    }

    /// Run a signature-building closure with the given generic parameters
    /// temporarily in scope.
    fn with_type_params<T>(&mut self, params: &[Ident], build: impl FnOnce(&mut Self) -> T) -> T {
        let saved = std::mem::replace(
            &mut self.active_type_params,
            params.iter().map(|param| param.name.clone()).collect(),
        );
        let result = build(self);
        self.active_type_params = saved;
        result
    }

    fn record_info(&mut self, decl: &RecordDecl) -> RecordInfo {
        let mut fields = Vec::new();
        let mut methods = Vec::new();
        for member in &decl.members {
            match member {
                RecordMember::Field(field) => {
                    fields.push(FieldInfo {
                        name: field.name.name.clone(),
                        ty: self.resolve_type(&field.ty),
                        mutable: field.mutable,
                        has_default: field.default.is_some(),
                        span: field.name.span,
                    });
                }
                RecordMember::Method(method) => {
                    methods.push(self.function_signature(method, &method.name.name));
                }
            }
        }
        RecordInfo {
            name: decl.name.name.clone(),
            unit: self.unit_name.clone(),
            type_params: decl
                .type_params
                .iter()
                .map(|param| param.name.clone())
                .collect(),
            fields,
            methods,
            span: decl.span,
        }
    }

    fn enum_info(&mut self, decl: &EnumDecl) -> EnumInfo {
        let variants = decl
            .variants
            .iter()
            .map(|variant| VariantInfo {
                name: variant.name.name.clone(),
                payload: variant
                    .payload
                    .iter()
                    .map(|payload| FieldInfo {
                        name: payload.name.name.clone(),
                        ty: self.resolve_type(&payload.ty),
                        mutable: false,
                        has_default: false,
                        span: payload.name.span,
                    })
                    .collect(),
                span: variant.name.span,
            })
            .collect();
        EnumInfo {
            name: decl.name.name.clone(),
            unit: self.unit_name.clone(),
            type_params: decl
                .type_params
                .iter()
                .map(|param| param.name.clone())
                .collect(),
            variants,
            span: decl.span,
        }
    }

    fn function_signature(&mut self, decl: &FnDecl, name: &str) -> FunctionSignature {
        FunctionSignature {
            name: name.to_string(),
            params: decl
                .params
                .iter()
                .map(|param| crate::symbols::ParamInfo {
                    name: param.name.name.clone(),
                    ty: self.resolve_type(&param.ty),
                    span: param.name.span,
                })
                .collect(),
            ret: match &decl.return_type {
                Some(ty) => self.resolve_type(ty),
                None => Type::Primitive(Primitive::Void),
            },
            explicit_return: decl.return_type.is_some(),
            type_params: decl
                .type_params
                .iter()
                .map(|param| param.name.clone())
                .collect(),
            variadic: false,
            span: decl.name.span,
        }
    }

    fn declare_type_symbol(&mut self, name: &Ident, decl: TypeDecl) {
        if builtins::is_predeclared_name(&name.name) {
            self.error_with_help(
                SemanticErrorCode::PredeclaredShadow,
                format!("`{}` is a predeclared name and may not be redeclared", name.name),
                name.span,
                "predeclared names are part of the language (D30)",
            );
            return;
        }
        if let Some(previous) = self.symbols.declare(&name.name, Symbol::Type(decl)) {
            let previous_span = symbol_span(&previous);
            self.error_with_help(
                SemanticErrorCode::DuplicateDefinition,
                format!("`{}` is declared twice in this unit", name.name),
                name.span,
                format!("the first declaration is at line {}", previous_span.start.line),
            );
        }
    }

    fn declare_function(&mut self, name: &Ident, signature: FunctionSignature) {
        if let Some(previous) = self
            .symbols
            .declare(&name.name, Symbol::Function(signature))
        {
            let previous_span = symbol_span(&previous);
            self.error_with_help(
                SemanticErrorCode::DuplicateDefinition,
                format!("`{}` is declared twice in this unit", name.name),
                name.span,
                format!("the first declaration is at line {}", previous_span.start.line),
            );
        }
    }

    fn declare_value(&mut self, name: &Ident, symbol: Symbol) {
        if builtins::is_predeclared_name(&name.name) {
            self.error_with_help(
                SemanticErrorCode::PredeclaredShadow,
                format!("`{}` is a predeclared name and may not be shadowed", name.name),
                name.span,
                "predeclared names are part of the language (D30)",
            );
            return;
        }
        if let Some(previous) = self.symbols.declare(&name.name, symbol) {
            let previous_span = symbol_span(&previous);
            self.error_with_help(
                SemanticErrorCode::DuplicateDefinition,
                format!("`{}` is declared twice in this unit", name.name),
                name.span,
                format!("the first declaration is at line {}", previous_span.start.line),
            );
        }
    }

    fn next_decl_order(&mut self) -> usize {
        self.decl_counter += 1;
        self.decl_counter
    }

    // ----------------------------------------------------------------------
    // phase 2: check the declarations
    // ----------------------------------------------------------------------

    fn check_items(&mut self) {
        for item in &self.unit.items {
            match item {
                Item::Const(decl) => self.check_unit_const(decl),
                Item::Var(decl) => self.check_unit_var(decl),
                Item::Fn(decl) => self.check_function(decl),
                Item::Record(decl) => self.check_record(decl),
                Item::Enum(decl) => self.check_enum(decl),
                Item::TypeAlias(decl) => {
                    let target = self.resolve_type(&decl.target);
                    if target.is_unknown() {
                        // already reported by `resolve_type`
                    }
                }
                Item::Security(_) | Item::Foreign(_) => {
                    // The security and FFI checkers are separate milestones.
                }
            }
        }
    }

    fn check_unit_const(&mut self, decl: &ConstDecl) {
        let expected = self.resolve_type(&decl.ty);
        self.const_order_limit = self.unit_consts.get(&decl.name.name).copied();
        let actual = self.check_expr(&decl.init, Some(&expected));
        self.const_order_limit = None;
        if !compatible(&expected, &actual) {
            self.error(
                SemanticErrorCode::TypeMismatch,
                format!(
                    "`{}` is declared `{}` but is initialized with `{}`",
                    decl.name.name,
                    expected.display(),
                    actual.display()
                ),
                decl.init.span(),
            );
        }
    }

    fn check_unit_var(&mut self, decl: &VarDecl) {
        let expected = self.resolve_type(&decl.ty);
        let actual = self.check_expr(&decl.init, Some(&expected));
        if !compatible(&expected, &actual) {
            self.error(
                SemanticErrorCode::TypeMismatch,
                format!(
                    "`{}` is declared `{}` but is initialized with `{}`",
                    decl.name.name,
                    expected.display(),
                    actual.display()
                ),
                decl.init.span(),
            );
        }
    }

    fn check_function(&mut self, decl: &FnDecl) {
        self.symbols.push_scope(ScopeKind::Function);

        // The type parameters are in scope inside the body — including in
        // the annotations of the parameters themselves.
        for param in &decl.type_params {
            self.symbols.declare(
                &param.name,
                Symbol::Type(TypeDecl::TypeParam(param.name.clone())),
            );
        }
        let saved_params = std::mem::replace(
            &mut self.active_type_params,
            decl.type_params.iter().map(|param| param.name.clone()).collect(),
        );
        for param in &decl.params {
            let ty = self.resolve_type(&param.ty);
            self.symbols.declare(
                &param.name.name,
                Symbol::Value(ValueSymbol {
                    ty,
                    mutable: false,
                    constant: false,
                    span: param.name.span,
                    decl_order: usize::MAX,
                }),
            );
        }

        let explicit_return = decl.return_type.is_some();
        self.current_return = if explicit_return {
            Some(self.resolve_type(decl.return_type.as_ref().unwrap()))
        } else {
            None
        };
        self.give_types.clear();
        self.give_spans.clear();

        let falls_off = block_falls_off(&decl.body);
        let inferred_void = !explicit_return && falls_off;
        if inferred_void {
            self.current_return = Some(Type::Primitive(Primitive::Void));
        }

        self.check_block(&decl.body);

        self.symbols.pop_scope();

        // Infer the return type when the declaration omitted it.
        let return_type = match &self.current_return {
            Some(ty) => ty.clone(),
            None => Type::Primitive(Primitive::Void),
        };
        let return_type = if explicit_return {
            return_type
        } else {
            let give_types = self.give_types.clone();
            let give_spans = self.give_spans.clone();
            self.infer_return_type(&give_types, &give_spans)
        };

        if explicit_return {
            if !return_type.is_unknown()
                && !compatible(&return_type, &Type::Primitive(Primitive::Void))
                && falls_off
            {
                self.error_with_help(
                    SemanticErrorCode::InvalidReturn,
                    format!(
                        "`{}` may finish without returning a `{}`",
                        decl.name.name,
                        return_type.display()
                    ),
                    decl.name.span,
                    "every path through the function must `give` a value, or the \
                     return type must be `Void`",
                );
            }
        } else if !return_type.is_unknown()
            && !compatible(&return_type, &Type::Primitive(Primitive::Void))
            && falls_off
        {
            self.error_with_help(
                SemanticErrorCode::InvalidReturn,
                format!(
                    "`{}` may finish without returning a value, so its return type is `Void`",
                    decl.name.name
                ),
                decl.name.span,
                "every path through the function must `give` a value",
            );
        }

        self.current_return = None;
        self.give_types.clear();
        self.give_spans.clear();
        self.active_type_params = saved_params;
    }

    /// The common type of the `give` expressions (M0.2 §4).
    fn infer_return_type(&mut self, gives: &[Type], spans: &[Span]) -> Type {
        let mut inferred: Option<Type> = None;
        let mut first_span = Span::new(
            tds_lexer::Location::new(1, 1, 0),
            tds_lexer::Location::new(1, 1, 0),
        );
        for (give, span) in gives.iter().zip(spans.iter()) {
            if give.is_unknown() {
                continue;
            }
            match &inferred {
                None => {
                    inferred = Some(give.clone());
                    first_span = *span;
                }
                Some(previous) => {
                    if !compatible(previous, give) {
                        self.error_with_help(
                            SemanticErrorCode::BranchTypeMismatch,
                            format!(
                                "the `give` expressions have different types (`{}` and `{}`); \
                                 add an explicit return type",
                                previous.display(),
                                give.display()
                            ),
                            *span,
                            format!("the first `give` is at line {}", first_span.start.line),
                        );
                        return Type::Unknown;
                    }
                }
            }
        }
        inferred.unwrap_or(Type::Primitive(Primitive::Void))
    }

    fn check_record(&mut self, decl: &RecordDecl) {
        let mut seen = std::collections::HashSet::new();
        for member in &decl.members {
            let (name, span) = match member {
                RecordMember::Field(field) => (&field.name.name, field.name.span),
                RecordMember::Method(method) => (&method.name.name, method.name.span),
            };
            if !seen.insert(name.clone()) {
                self.error_with_help(
                    SemanticErrorCode::DuplicateDefinition,
                    format!("`{}` is declared twice in record `{}`", name, decl.name.name),
                    span,
                    format!("the first declaration is in `{}`", decl.name.name),
                );
            }
        }
        for member in &decl.members {
            if let RecordMember::Field(field) = member {
                if let Some(default) = &field.default {
                    let expected = self.resolve_type(&field.ty);
                    let actual = self.check_expr(default, Some(&expected));
                    if !compatible(&expected, &actual) {
                        self.error(
                            SemanticErrorCode::TypeMismatch,
                            format!(
                                "field `{}` is declared `{}` but defaults to `{}`",
                                field.name.name,
                                expected.display(),
                                actual.display()
                            ),
                            default.span(),
                        );
                    }
                }
            }
        }
        for member in &decl.members {
            if let RecordMember::Method(method) = member {
                self.check_method(&decl.members, method);
            }
        }
    }

    fn check_method(&mut self, members: &[RecordMember], method: &FnDecl) {
        self.symbols.push_scope(ScopeKind::Function);

        // The record's fields are in scope inside a method body.
        for field in members {
            if let RecordMember::Field(field) = field {
                let ty = self.resolve_type(&field.ty);
                self.symbols.declare(
                    &field.name.name,
                    Symbol::Value(ValueSymbol {
                        ty,
                        mutable: field.mutable,
                        constant: false,
                        span: field.name.span,
                        decl_order: usize::MAX,
                    }),
                );
            }
        }

        for param in &method.type_params {
            self.symbols.declare(
                &param.name,
                Symbol::Type(TypeDecl::TypeParam(param.name.clone())),
            );
        }
        let saved_params = std::mem::replace(
            &mut self.active_type_params,
            method.type_params.iter().map(|param| param.name.clone()).collect(),
        );
        for param in &method.params {
            let ty = self.resolve_type(&param.ty);
            self.symbols.declare(
                &param.name.name,
                Symbol::Value(ValueSymbol {
                    ty,
                    mutable: false,
                    constant: false,
                    span: param.name.span,
                    decl_order: usize::MAX,
                }),
            );
        }

        let explicit_return = method.return_type.is_some();
        self.current_return = if explicit_return {
            Some(self.resolve_type(method.return_type.as_ref().unwrap()))
        } else {
            None
        };
        self.give_types.clear();
        self.give_spans.clear();
        let falls_off = block_falls_off(&method.body);
        if !explicit_return && falls_off {
            self.current_return = Some(Type::Primitive(Primitive::Void));
        }

        self.check_block(&method.body);
        self.symbols.pop_scope();

        let return_type = self.current_return.clone().unwrap_or(Type::Primitive(Primitive::Void));
        if !return_type.is_unknown()
            && !compatible(&return_type, &Type::Primitive(Primitive::Void))
            && falls_off
        {
            self.error_with_help(
                SemanticErrorCode::InvalidReturn,
                format!(
                    "method `{}` may finish without returning a `{}`",
                    method.name.name,
                    return_type.display()
                ),
                method.name.span,
                "every path through the method must `give` a value",
            );
        }

        self.current_return = None;
        self.give_types.clear();
        self.give_spans.clear();
        self.active_type_params = saved_params;
    }

    fn check_enum(&mut self, decl: &EnumDecl) {
        let mut seen = std::collections::HashSet::new();
        for variant in &decl.variants {
            if !seen.insert(variant.name.name.clone()) {
                self.error_with_help(
                    SemanticErrorCode::DuplicateDefinition,
                    format!("variant `{}` is declared twice in enum `{}`", variant.name.name, decl.name.name),
                    variant.name.span,
                    format!("the first declaration is in `{}`", decl.name.name),
                );
            }
        }
        let mut seen_methods = std::collections::HashSet::new();
        for method in &decl.methods {
            if !seen_methods.insert(method.name.name.clone()) {
                self.error_with_help(
                    SemanticErrorCode::DuplicateDefinition,
                    format!("method `{}` is declared twice in enum `{}`", method.name.name, decl.name.name),
                    method.name.span,
                    format!("the first declaration is in `{}`", decl.name.name),
                );
            }
        }
        for method in &decl.methods {
            self.check_method(&[], method);
        }
    }

    // ----------------------------------------------------------------------
    // statements
    // ----------------------------------------------------------------------

    fn check_block(&mut self, block: &Block) {
        self.symbols.push_scope(ScopeKind::Block);
        for statement in &block.statements {
            self.check_stmt(statement);
        }
        self.symbols.pop_scope();
    }

    fn check_stmt(&mut self, stmt: &Stmt) {
        match stmt {
            Stmt::LocalVar(binding) => self.check_local_binding(binding, true),
            Stmt::LocalConst(binding) => self.check_local_binding(binding, false),
            Stmt::Assign(assign) => self.check_assignment(assign),
            Stmt::Expr(expr_stmt) => {
                self.check_expr(&expr_stmt.expr, None);
            }
            Stmt::Give(give) => self.check_give(give),
            Stmt::Stop(_) | Stmt::Next(_) => {}
            Stmt::When(when) => self.check_when_statement(when),
            Stmt::While(while_stmt) => {
                let condition = self.check_expr(&while_stmt.condition, Some(&Type::Primitive(Primitive::Bool)));
                self.require_bool(&condition, while_stmt.condition.span());
                self.check_block(&while_stmt.body);
            }
            Stmt::Loop(loop_stmt) => self.check_block(&loop_stmt.body),
            Stmt::For(for_stmt) => {
                let iterable = self.check_expr(&for_stmt.iterable, None);
                let element = match &iterable {
                    Type::Range(inner) => (**inner).clone(),
                    other => {
                        if !other.is_unknown() {
                            self.error_with_help(
                                SemanticErrorCode::TypeMismatch,
                                format!(
                                    "`for` needs a range, but this is `{}`",
                                    other.display()
                                ),
                                for_stmt.iterable.span(),
                                "write `for i in 0 .. 10 do … end`",
                            );
                        }
                        Type::Unknown
                    }
                };
                self.symbols.push_scope(ScopeKind::Block);
                self.symbols.declare(
                    &for_stmt.binding.name,
                    Symbol::Value(ValueSymbol {
                        ty: element,
                        mutable: false,
                        constant: false,
                        span: for_stmt.binding.span,
                        decl_order: usize::MAX,
                    }),
                );
                self.check_block(&for_stmt.body);
                self.symbols.pop_scope();
            }
            Stmt::Each(each) => {
                let iterable = self.check_expr(&each.iterable, None);
                let element = self.element_type_of(&iterable, each.iterable.span());
                self.symbols.push_scope(ScopeKind::Block);
                self.symbols.declare(
                    &each.binding.name,
                    Symbol::Value(ValueSymbol {
                        ty: element,
                        mutable: false,
                        constant: false,
                        span: each.binding.span,
                        decl_order: usize::MAX,
                    }),
                );
                self.check_block(&each.body);
                self.symbols.pop_scope();
            }
            Stmt::Defer(block) | Stmt::Arena(block) | Stmt::Unsafe(block) => {
                self.check_block(block);
            }
            Stmt::Block(block) => self.check_block(block),
        }
    }

    /// The element type of an iterable (M0.2 §4).
    fn element_type_of(&mut self, iterable: &Type, span: Span) -> Type {
        match iterable {
            Type::Generic { name, args } if name == "Array" || name == "List" || name == "Set" => {
                args.first().cloned().unwrap_or(Type::Unknown)
            }
            Type::Generic { name, args } if name == "Map" => {
                // A map yields `(K, V)` pairs.
                match (args.first(), args.get(1)) {
                    (Some(key), Some(value)) => Type::Tuple(vec![key.clone(), value.clone()]),
                    _ => Type::Unknown,
                }
            }
            Type::Primitive(Primitive::Text) => Type::Primitive(Primitive::Char),
            Type::Unknown => Type::Unknown,
            other => {
                self.error_with_help(
                    SemanticErrorCode::TypeMismatch,
                    format!("`each` needs a collection, but this is `{}`", other.display()),
                    span,
                    "collections are `Array[T]`, `List[T]`, `Set[T]`, `Map[K, V]` or `Text`",
                );
                Type::Unknown
            }
        }
    }

    fn check_local_binding(&mut self, binding: &LocalBinding, mutable: bool) {
        let declared = binding.ty.as_ref().map(|ty| self.resolve_type(ty));
        let actual = self.check_expr(&binding.init, declared.as_ref());
        let ty = match declared {
            Some(declared) => {
                if !compatible(&declared, &actual) {
                    self.error(
                        SemanticErrorCode::TypeMismatch,
                        format!(
                            "`{}` is declared `{}` but is initialized with `{}`",
                            binding.name.name,
                            declared.display(),
                            actual.display()
                        ),
                        binding.init.span(),
                    );
                }
                declared
            }
            None => {
                if actual.is_unknown() && self.needs_annotation(&binding.init) {
                    self.error_with_help(
                        SemanticErrorCode::CannotInfer,
                        format!(
                            "the type of `{}` cannot be inferred from its initializer",
                            binding.name.name
                        ),
                        binding.name.span,
                        "add an explicit type annotation",
                    );
                }
                actual
            }
        };

        if builtins::is_predeclared_name(&binding.name.name) {
            self.error_with_help(
                SemanticErrorCode::PredeclaredShadow,
                format!(
                    "`{}` is a predeclared name and may not be shadowed",
                    binding.name.name
                ),
                binding.name.span,
                "predeclared names are part of the language (D30)",
            );
            return;
        }

        if let Some(previous) = self.symbols.declare(
            &binding.name.name,
            Symbol::Value(ValueSymbol {
                ty,
                mutable,
                constant: !mutable,
                span: binding.name.span,
                decl_order: usize::MAX,
            }),
        ) {
            let previous_span = symbol_span(&previous);
            self.error_with_help(
                SemanticErrorCode::DuplicateDefinition,
                format!("`{}` is declared twice in this scope", binding.name.name),
                binding.name.span,
                format!("the first declaration is at line {}", previous_span.start.line),
            );
        }
    }

    /// True when M0.2 §3 explicitly requires an annotation for this
    /// initializer. Everything else that is `Unknown` is a deferred construct
    /// and must not produce a false `TDS-T0003`.
    fn needs_annotation(&self, expr: &Expr) -> bool {
        match expr {
            Expr::NoneLiteral { .. } => true,
            Expr::Paren { inner, .. } => self.needs_annotation(inner),
            Expr::Call { callee, .. } => match callee.as_ref() {
                Expr::Ident(ident) => matches!(ident.name.as_str(), "some" | "ok" | "err"),
                Expr::Member { name: MemberName::Ident(field), .. } => {
                    matches!(field.name.as_str(), "some" | "ok" | "err")
                }
                _ => false,
            },
            _ => false,
        }
    }

    fn check_assignment(&mut self, assign: &AssignStmt) {
        let target_type = self.check_expr(&assign.target, None);
        self.check_place_mutability(&assign.target);

        let expected = target_type.deref().clone();
        let actual = self.check_expr(&assign.value, Some(&expected));

        if assign.op != AssignOp::Assign {
            // `place op= e` behaves as `place = place op e` (M0.2 §5.1).
            let combined = self.binary_result_type(assign.op.as_op(), &expected, &actual);
            if let Some(result) = combined {
                if !compatible(&expected, &result) {
                    self.error(
                        SemanticErrorCode::TypeMismatch,
                        format!(
                            "`{}` cannot be updated with `{}`",
                            expected.display(),
                            actual.display()
                        ),
                        assign.value.span(),
                    );
                }
            }
            return;
        }

        if !compatible(&expected, &actual) {
            self.error(
                SemanticErrorCode::TypeMismatch,
                format!(
                    "cannot assign `{}` to a place of type `{}`",
                    actual.display(),
                    expected.display()
                ),
                assign.value.span(),
            );
        }
    }

    /// The mutability rule of D32: the root binding must be `var`, and every
    /// record field traversed must have been declared with `var`.
    fn check_place_mutability(&mut self, target: &Expr) {
        match target {
            Expr::Ident(ident) => {
                match self.symbols.lookup(&ident.name) {
                    Some(Symbol::Value(value)) => {
                        if !value.mutable {
                            let kind = if value.constant { "constant" } else { "immutable" };
                            self.error_with_help(
                                SemanticErrorCode::ImmutableAssignment,
                                format!("`{}` is {} and cannot be assigned to", ident.name, kind),
                                ident.span,
                                "only a `var` binding can be reassigned (D1, D32)",
                            );
                        }
                    }
                    Some(_) => {}
                    None => {}
                }
            }
            Expr::Member { base, name, span } => {
                self.check_place_mutability(base);
                if let MemberName::Ident(field) = name {
                    let base_type = self.check_expr(base, None);
                    if let Some(record) = self.record_of(&base_type) {
                        if let Some(info) = record.fields.iter().find(|f| f.name == field.name) {
                            if !info.mutable {
                                self.error_with_help(
                                    SemanticErrorCode::ImmutableAssignment,
                                    format!(
                                        "field `{}` is immutable and cannot be assigned to",
                                        field.name
                                    ),
                                    field.span,
                                    "a field must be declared with `var` to be assignable (D20, D32)",
                                );
                            }
                        }
                    } else if let Type::Tuple(_) = base_type {
                        self.error_with_help(
                            SemanticErrorCode::ImmutableAssignment,
                            "tuple elements are immutable and cannot be assigned to",
                            *span,
                            "tuples are immutable everywhere (D32)",
                        );
                    }
                } else if let MemberName::TupleIndex(_) = name {
                    self.error_with_help(
                        SemanticErrorCode::ImmutableAssignment,
                        "tuple elements are immutable and cannot be assigned to",
                        *span,
                        "tuples are immutable everywhere (D32)",
                    );
                }
            }
            Expr::Index { base, .. } => {
                // Index assignment needs a mutable root only (M0.2 §5.1).
                self.check_place_mutability(base);
            }
            _ => {}
        }
    }

    fn check_give(&mut self, give: &GiveStmt) {
        let expected = self.current_return.clone();
        match &give.value {
            None => {
                let expected = expected.unwrap_or(Type::Primitive(Primitive::Void));
                if !compatible(&expected, &Type::Primitive(Primitive::Void)) {
                    self.error_with_help(
                        SemanticErrorCode::InvalidReturn,
                        format!(
                            "`give;` returns no value, but this function returns `{}`",
                            expected.display()
                        ),
                        give.span,
                        "write `give <value>;`",
                    );
                }
            }
            Some(value) => {
                let actual = self.check_expr(value, expected.as_ref());
                self.give_types.push(actual.clone());
                self.give_spans.push(value.span());
                if let Some(expected) = &expected {
                    if !compatible(expected, &actual) {
                        self.error(
                            SemanticErrorCode::InvalidReturn,
                            format!(
                                "this function returns `{}` but `give` produces `{}`",
                                expected.display(),
                                actual.display()
                            ),
                            value.span(),
                        );
                    }
                }
            }
        }
    }

    fn check_when_statement(&mut self, when: &WhenStmt) {
        for clause in &when.clauses {
            let condition =
                self.check_expr(&clause.condition, Some(&Type::Primitive(Primitive::Bool)));
            self.require_bool(&condition, clause.condition.span());
            self.check_block(&clause.body);
        }
        if let Some(otherwise) = &when.otherwise {
            self.check_block(otherwise);
        }
    }

    fn require_bool(&mut self, ty: &Type, span: Span) {
        if ty.is_unknown() {
            return;
        }
        if !compatible(&Type::Primitive(Primitive::Bool), ty) {
            self.error_with_help(
                SemanticErrorCode::InvalidCondition,
                format!("a condition must be `Bool`, but this is `{}`", ty.display()),
                span,
                "compare the value explicitly, e.g. `when x > 0 do … end`",
            );
        }
    }

    // ----------------------------------------------------------------------
    // types
    // ----------------------------------------------------------------------

    /// Resolve a type expression into a [`Type`].
    fn resolve_type(&mut self, expr: &TypeExpr) -> Type {
        match expr {
            TypeExpr::Named { path, args, span } => self.resolve_named_type(path, args, *span),
            TypeExpr::Tuple { elements, .. } => Type::Tuple(
                elements
                    .iter()
                    .map(|element| self.resolve_type(element))
                    .collect(),
            ),
            TypeExpr::Fn {
                params, return_type, ..
            } => Type::Function {
                params: params.iter().map(|param| self.resolve_type(param)).collect(),
                ret: Box::new(match return_type {
                    Some(ret) => self.resolve_type(ret),
                    None => Type::Primitive(Primitive::Void),
                }),
            },
            TypeExpr::Paren { inner, .. } => self.resolve_type(inner),
        }
    }

    fn resolve_named_type(&mut self, path: &[Ident], args: &[TypeExpr], span: Span) -> Type {
        if path.is_empty() {
            return Type::Unknown;
        }

        // A qualified name (`a.b.C`) is not resolvable without cross-unit
        // resolution; an imported unit's members are opaque for now.
        if path.len() > 1 {
            let head = &path[0].name;
            if self.symbols.lookup(head).is_some() {
                return Type::Unknown;
            }
            self.error(
                SemanticErrorCode::UnknownType,
                format!("unknown type `{}`", type_path(path)),
                span,
            );
            return Type::Unknown;
        }

        let name = &path[0].name;

        if self.active_type_params.iter().any(|param| param == name) {
            return Type::Param(name.clone());
        }

        // A type alias is transparent: resolve its target.
        if let Some((target, _)) = self.aliases.get(name).cloned() {
            if self.alias_depth > 16 {
                return Type::Unknown;
            }
            self.alias_depth += 1;
            let resolved = self.resolve_type(&target);
            self.alias_depth -= 1;
            return resolved;
        }

        let decl = self.symbols.lookup(name).cloned();
        match decl {
            Some(Symbol::Type(decl)) => match decl {
                TypeDecl::Predeclared { name, arity } => {
                    let resolved_args: Vec<Type> =
                        args.iter().map(|arg| self.resolve_type(arg)).collect();
                    if arity == 0 {
                        if !resolved_args.is_empty() {
                            self.error(
                                SemanticErrorCode::TypeMismatch,
                                format!("`{}` does not take type arguments", name),
                                span,
                            );
                            return Type::Unknown;
                        }
                        primitive_by_name(&name).unwrap_or(Type::Unknown)
                    } else {
                        if resolved_args.len() != arity {
                            self.error(
                                SemanticErrorCode::ArityMismatch,
                                format!(
                                    "`{}` takes {} type argument(s), but {} were given",
                                    name,
                                    arity,
                                    resolved_args.len()
                                ),
                                span,
                            );
                            return Type::Unknown;
                        }
                        Type::Generic {
                            name,
                            args: resolved_args,
                        }
                    }
                }
                TypeDecl::Record(info) => {
                    let resolved_args: Vec<Type> =
                        args.iter().map(|arg| self.resolve_type(arg)).collect();
                    if !info.type_params.is_empty()
                        && !resolved_args.is_empty()
                        && resolved_args.len() != info.type_params.len()
                    {
                        self.error(
                            SemanticErrorCode::ArityMismatch,
                            format!(
                                "`{}` takes {} type argument(s), but {} were given",
                                info.name,
                                info.type_params.len(),
                                resolved_args.len()
                            ),
                            span,
                        );
                        return Type::Unknown;
                    }
                    if !info.type_params.is_empty() && resolved_args.is_empty() {
                        self.error_with_help(
                            SemanticErrorCode::CannotInfer,
                            format!("`{}` is generic and needs type arguments", name),
                            span,
                            format!("write `{}[{}]`", name, info.type_params.join(", ")),
                        );
                        return Type::Unknown;
                    }
                    Type::Named {
                        unit: info.unit,
                        name: info.name,
                        args: resolved_args,
                    }
                }
                TypeDecl::Enum(info) => {
                    let resolved_args: Vec<Type> =
                        args.iter().map(|arg| self.resolve_type(arg)).collect();
                    if !info.type_params.is_empty()
                        && !resolved_args.is_empty()
                        && resolved_args.len() != info.type_params.len()
                    {
                        self.error(
                            SemanticErrorCode::ArityMismatch,
                            format!(
                                "`{}` takes {} type argument(s), but {} were given",
                                info.name,
                                info.type_params.len(),
                                resolved_args.len()
                            ),
                            span,
                        );
                        return Type::Unknown;
                    }
                    if !info.type_params.is_empty() && resolved_args.is_empty() {
                        self.error_with_help(
                            SemanticErrorCode::CannotInfer,
                            format!("`{}` is generic and needs type arguments", name),
                            span,
                            format!("write `{}[{}]`", name, info.type_params.join(", ")),
                        );
                        return Type::Unknown;
                    }
                    Type::Named {
                        unit: info.unit,
                        name: info.name,
                        args: resolved_args,
                    }
                }
                TypeDecl::TypeParam(name) => Type::Param(name),
            },
            Some(_) => {
                self.error(
                    SemanticErrorCode::UnknownType,
                    format!("`{}` is not a type", name),
                    span,
                );
                Type::Unknown
            }
            None => {
                self.error(
                    SemanticErrorCode::UnknownType,
                    format!("unknown type `{}`", name),
                    span,
                );
                Type::Unknown
            }
        }
    }

    fn record_of(&self, ty: &Type) -> Option<&RecordInfo> {
        match ty {
            Type::Named { unit, name, .. } => {
                self.records.get(&format!("{}.{}", unit, name))
            }
            _ => None,
        }
    }

    /// True when `ty` is an enum whose variants all carry no payload.
    fn payload_free_enum(&self, ty: &Type) -> bool {
        self.enum_of(ty)
            .map(|info| info.variants.iter().all(|variant| variant.payload.is_empty()))
            .unwrap_or(false)
    }

    fn enum_of(&self, ty: &Type) -> Option<&EnumInfo> {
        match ty {
            Type::Named { unit, name, .. } => self.enums.get(&format!("{}.{}", unit, name)),
            _ => None,
        }
    }

    // ----------------------------------------------------------------------
    // expressions
    // ----------------------------------------------------------------------

    /// Check an expression and return its type.
    ///
    /// `expected` is the contextual type (M0.2 §3): it lets an integer or
    /// float literal adapt to the type the context asks for.
    fn check_expr(&mut self, expr: &Expr, expected: Option<&Type>) -> Type {
        match expr {
            Expr::Ident(ident) => {
                match self.symbols.lookup(&ident.name).cloned() {
                    Some(Symbol::Value(value)) => value.ty,
                    Some(Symbol::Function(signature)) => Type::Function {
                        params: signature.params.iter().map(|param| param.ty.clone()).collect(),
                        ret: Box::new(signature.ret),
                    },
                    Some(Symbol::Type(_)) | Some(Symbol::Unit(_)) => Type::Unknown,
                    None => {
                        if self.suppress_unknown_ident > 0 {
                            return Type::Unknown;
                        }
                        self.error_with_help(
                            SemanticErrorCode::UnknownIdentifier,
                            format!("unknown identifier `{}`", ident.name),
                            ident.span,
                            "every name must be declared, imported or predeclared (D87)",
                        );
                        Type::Unknown
                    }
                }
            }
            Expr::IntLiteral { span, value } => {
                let literal = parse_int_literal(value).unwrap_or(0);
                match expected.and_then(|ty| ty.as_primitive()) {
                    Some(primitive) if primitive.is_integer() => {
                        if !integer_literal_fits(primitive, literal) {
                            self.error_with_help(
                                SemanticErrorCode::LiteralOutOfRange,
                                format!(
                                    "the literal `{}` does not fit in `{}`",
                                    value,
                                    primitive.name()
                                ),
                                *span,
                                "choose a wider type or a smaller value",
                            );
                        }
                        Type::Primitive(primitive)
                    }
                    _ => Type::Primitive(Primitive::Int64),
                }
            }
            Expr::FloatLiteral { span, value } => {
                let literal = parse_float_literal(value).unwrap_or(0.0);
                match expected.and_then(|ty| ty.as_primitive()) {
                    Some(primitive) if primitive.is_float() => {
                        if !float_literal_fits(primitive, literal) {
                            self.error_with_help(
                                SemanticErrorCode::LiteralOutOfRange,
                                format!(
                                    "the literal `{}` is not representable in `{}`",
                                    value,
                                    primitive.name()
                                ),
                                *span,
                                "choose a wider type or a smaller value",
                            );
                        }
                        Type::Primitive(primitive)
                    }
                    _ => Type::Primitive(Primitive::Float64),
                }
            }
            Expr::TextLiteral { .. } => Type::Primitive(Primitive::Text),
            Expr::CharLiteral { .. } => Type::Primitive(Primitive::Char),
            Expr::BoolLiteral { .. } => Type::Primitive(Primitive::Bool),
            Expr::NoneLiteral { span } => match expected {
                Some(Type::Generic { name, args }) if name == "Option" => Type::Generic {
                    name: name.clone(),
                    args: args.clone(),
                },
                _ => {
                    self.error_with_help(
                        SemanticErrorCode::CannotInfer,
                        "the type of `none` cannot be inferred here",
                        *span,
                        "add an annotation, e.g. `const x: Option[Text] := none;`",
                    );
                    Type::Unknown
                }
            },
            Expr::Unit { .. } => Type::Primitive(Primitive::Void),
            Expr::Tuple { elements, .. } => Type::Tuple(
                elements
                    .iter()
                    .map(|element| self.check_expr(element, None))
                    .collect(),
            ),
            Expr::Paren { inner, .. } => self.check_expr(inner, expected),
            Expr::Array { elements, .. } => {
                let element_expected = match expected {
                    Some(Type::Generic { name, args }) if name == "Array" => args.first().cloned(),
                    _ => None,
                };
                let mut element_type: Option<Type> = None;
                for element in elements {
                    let actual = self.check_expr(element, element_expected.as_ref());
                    match &element_type {
                        None => element_type = Some(actual),
                        Some(previous) => {
                            if !compatible(previous, &actual) {
                                self.error(
                                    SemanticErrorCode::BranchTypeMismatch,
                                    format!(
                                        "the array elements have different types (`{}` and `{}`)",
                                        previous.display(),
                                        actual.display()
                                    ),
                                    element.span(),
                                );
                                element_type = Some(Type::Unknown);
                            }
                        }
                    }
                }
                Type::Generic {
                    name: "Array".to_string(),
                    args: vec![element_type.unwrap_or(Type::Unknown)],
                }
            }
            Expr::FnLiteral(literal) => {
                self.symbols.push_scope(ScopeKind::Function);
                for param in &literal.params {
                    let ty = self.resolve_type(&param.ty);
                    self.symbols.declare(
                        &param.name.name,
                        Symbol::Value(ValueSymbol {
                            ty,
                            mutable: false,
                            constant: false,
                            span: param.name.span,
                            decl_order: usize::MAX,
                        }),
                    );
                }
                let explicit = literal.return_type.is_some();
                self.current_return = literal.return_type.as_ref().map(|ty| self.resolve_type(ty));
                self.give_types.clear();
        self.give_spans.clear();
                let falls_off = block_falls_off(&literal.body);
                if !explicit && falls_off {
                    self.current_return = Some(Type::Primitive(Primitive::Void));
                }
                self.check_block(&literal.body);
                self.symbols.pop_scope();
                let ret = self.current_return.clone().unwrap_or(Type::Primitive(Primitive::Void));
                self.current_return = None;
                self.give_types.clear();
        self.give_spans.clear();
                Type::Function {
                    params: literal
                        .params
                        .iter()
                        .map(|param| self.resolve_type(&param.ty))
                        .collect(),
                    ret: Box::new(ret),
                }
            }
            Expr::When(when) => self.check_when_expression(when, expected),
            Expr::Allocation { target, .. } => self.check_expr(target, expected),
            Expr::Unary { op, operand, span } => {
                let operand_type = self.check_expr(operand, expected);
                match op {
                    UnaryOp::Neg => {
                        match operand_type.as_primitive() {
                            Some(primitive) if primitive.is_signed_integer() || primitive.is_float() => {
                                Type::Primitive(primitive)
                            }
                            Some(primitive) if primitive.is_numeric() => {
                                self.error_with_help(
                                    SemanticErrorCode::InvalidOperands,
                                    format!("`-` is not defined for `{}`", primitive.name()),
                                    *span,
                                    "unsigned values cannot be negated; use a signed type",
                                );
                                Type::Unknown
                            }
                            _ => {
                                if !operand_type.is_unknown() {
                                    self.error(
                                        SemanticErrorCode::InvalidOperands,
                                        format!("`-` is not defined for `{}`", operand_type.display()),
                                        *span,
                                    );
                                }
                                Type::Unknown
                            }
                        }
                    }
                    UnaryOp::Not => {
                        if compatible(&Type::Primitive(Primitive::Bool), &operand_type) {
                            Type::Primitive(Primitive::Bool)
                        } else {
                            if !operand_type.is_unknown() {
                                self.error(
                                    SemanticErrorCode::InvalidOperands,
                                    format!("`not` is not defined for `{}`", operand_type.display()),
                                    *span,
                                );
                            }
                            Type::Unknown
                        }
                    }
                }
            }
            Expr::Binary {
                op,
                left,
                right,
                span,
            } => self.check_binary(*op, left, right, *span, expected),
            Expr::Borrow {
                mutable, operand, ..
            } => {
                let inner = self.check_expr(operand, None);
                Type::Borrow {
                    mutable: *mutable,
                    inner: Box::new(inner),
                }
            }
            Expr::Cast { expr, ty, span } => {
                let source = self.check_expr(expr, None);
                let target = self.resolve_type(ty);
                if !cast_is_allowed(&source, &target) {
                    self.error_with_help(
                        SemanticErrorCode::TypeMismatch,
                        format!(
                            "there is no conversion from `{}` to `{}`",
                            source.display(),
                            target.display()
                        ),
                        *span,
                        "TideScript has no implicit conversions (D27); `as` only converts \
                         between numbers, `Char` and `UInt32`, and `Dynamic`",
                    );
                }
                target
            }
            Expr::Call {
                callee,
                args,
                span,
            } => self.check_call(callee, args, *span, expected),
            Expr::Index {
                base, indices, span, ..
            } => self.check_index(base, indices, *span),
            Expr::Member { base, name, span } => self.check_member(base, name, *span),
            Expr::Propagate { expr, span } => self.check_propagate(expr, *span),
        }
    }

    fn check_when_expression(&mut self, when: &WhenExpr, expected: Option<&Type>) -> Type {
        let mut result: Option<Type> = None;
        for branch in &when.branches {
            if let Some(condition) = &branch.condition {
                let condition_type =
                    self.check_expr(condition, Some(&Type::Primitive(Primitive::Bool)));
                self.require_bool(&condition_type, condition.span());
            }
            let branch_type = self.check_expr(&branch.value, expected);
            match &result {
                None => result = Some(branch_type),
                Some(previous) => {
                    if !compatible(previous, &branch_type) {
                        self.error(
                            SemanticErrorCode::BranchTypeMismatch,
                            format!(
                                "the branches of this `when` have different types (`{}` and `{}`)",
                                previous.display(),
                                branch_type.display()
                            ),
                            branch.value.span(),
                        );
                        result = Some(Type::Unknown);
                    }
                }
            }
        }
        result.unwrap_or(Type::Unknown)
    }

    fn check_binary(
        &mut self,
        op: BinaryOp,
        left: &Expr,
        right: &Expr,
        span: Span,
        expected: Option<&Type>,
    ) -> Type {
        use BinaryOp::*;

        // `in` and the range operators have their own operand rules.
        match op {
            Range | RangeInclusive => {
                let start = self.check_expr(left, expected);
                let end = self.check_expr(right, expected);
                let start = start.deref().clone();
                let end = end.deref().clone();
                if start.is_unknown() || end.is_unknown() {
                    return Type::Unknown;
                }
                return match (start.as_primitive(), end.as_primitive()) {
                    (Some(a), Some(b)) if a.is_integer() && b.is_integer() => {
                        if a != b {
                            self.error(
                                SemanticErrorCode::TypeMismatch,
                                format!(
                                    "the ends of a range must have the same type (`{}` and `{}`)",
                                    a.name(),
                                    b.name()
                                ),
                                span,
                            );
                            return Type::Unknown;
                        }
                        Type::Range(Box::new(Type::Primitive(a)))
                    }
                    _ => {
                        self.error(
                            SemanticErrorCode::InvalidOperands,
                            "a range needs integer operands",
                            span,
                        );
                        Type::Unknown
                    }
                };
            }
            In => {
                let needle = self.check_expr(left, None);
                let haystack = self.check_expr(right, None);
                if haystack.is_unknown() || needle.is_unknown() {
                    return Type::Unknown;
                }
                return match &haystack {
                    Type::Generic { name, args } if name == "Array" || name == "List" || name == "Set" => {
                        let element = args.first().cloned().unwrap_or(Type::Unknown);
                        if !compatible(&element, &needle) {
                            self.error(
                                SemanticErrorCode::TypeMismatch,
                                format!(
                                    "`in` needs a `{}` in a collection of `{}`",
                                    needle.display(),
                                    element.display()
                                ),
                                span,
                            );
                        }
                        Type::Primitive(Primitive::Bool)
                    }
                    Type::Generic { name, args } if name == "Map" => {
                        let key = args.first().cloned().unwrap_or(Type::Unknown);
                        if !compatible(&key, &needle) {
                            self.error(
                                SemanticErrorCode::TypeMismatch,
                                format!(
                                    "`in` needs a `{}` in a map keyed by `{}`",
                                    needle.display(),
                                    key.display()
                                ),
                                span,
                            );
                        }
                        Type::Primitive(Primitive::Bool)
                    }
                    Type::Range(inner) => {
                        if !compatible(inner.deref(), &needle) {
                            self.error(
                                SemanticErrorCode::TypeMismatch,
                                format!(
                                    "`in` on a range of `{}` needs `{}`, not `{}`",
                                    inner.deref().display(),
                                    inner.deref().display(),
                                    needle.display()
                                ),
                                span,
                            );
                        }
                        return Type::Primitive(Primitive::Bool);
                    }
                    Type::Primitive(Primitive::Text) => {
                        if !compatible(&Type::Primitive(Primitive::Text), &needle)
                            && !compatible(&Type::Primitive(Primitive::Char), &needle)
                        {
                            self.error(
                                SemanticErrorCode::TypeMismatch,
                                format!(
                                    "`in` on `Text` needs a `Text` or `Char`, not `{}`",
                                    needle.display()
                                ),
                                span,
                            );
                        }
                        Type::Primitive(Primitive::Bool)
                    }
                    other => {
                        self.error(
                            SemanticErrorCode::InvalidOperands,
                            format!("`in` is not defined for `{}`", other.display()),
                            span,
                        );
                        Type::Unknown
                    }
                };
            }
            _ => {}
        }

        let left_type = self.check_expr(left, expected);
        let right_context = left_type.deref().clone();
        let right_type = self.check_expr(right, Some(&right_context));

        if matches!(op, Eq | NotEq)
            && is_collection(&left_type)
            && is_collection(&right_type)
        {
            self.error_with_help(
                SemanticErrorCode::InvalidOperands,
                "collection equality is not defined in M0.2",
                span,
                "use an explicit stdlib comparison when it exists",
            );
            return Type::Unknown;
        }

        match self.binary_result_type(op, &left_type, &right_type) {
            Some(result) => result,
            None => {
                if !left_type.is_unknown() && !right_type.is_unknown() {
                    let left_primitive = left_type.deref().as_primitive();
                    let right_primitive = right_type.deref().as_primitive();
                    if let (Some(a), Some(b)) = (left_primitive, right_primitive) {
                        if a.is_numeric() && b.is_numeric() && a != b {
                            self.error_with_help(
                                SemanticErrorCode::TypeMismatch,
                                format!(
                                    "`{}` has mixed operand types `{}` and `{}`",
                                    op.as_str(),
                                    a.name(),
                                    b.name()
                                ),
                                span,
                                "convert explicitly with `as` (D27)",
                            );
                            return Type::Unknown;
                        }
                    }
                    self.error(
                        SemanticErrorCode::InvalidOperands,
                        format!(
                            "`{}` is not defined for `{}` and `{}`",
                            op.as_str(),
                            left_type.display(),
                            right_type.display()
                        ),
                        span,
                    );
                }
                Type::Unknown
            }
        }
    }

    /// The result type of a binary operator, or `None` when the operands do
    /// not fit the operator at all.
    fn binary_result_type(&self, op: BinaryOp, left: &Type, right: &Type) -> Option<Type> {
        use BinaryOp::*;
        if left.is_unknown() || right.is_unknown() {
            return Some(Type::Unknown);
        }
        let left = left.deref();
        let right = right.deref();
        let left_primitive = left.as_primitive();
        let right_primitive = right.as_primitive();

        match op {
            Add | Sub | Mul | Div | Rem => {
                if left_primitive == right_primitive {
                    let primitive = left_primitive?;
                    if primitive.is_integer() || primitive.is_float() {
                        return Some(Type::Primitive(primitive));
                    }
                    if primitive == Primitive::Text && op == Add {
                        // `+` is the only non-numeric addition (M0.2 §5.5).
                        return Some(Type::Primitive(Primitive::Text));
                    }
                }
                None
            }
            BitOr | BitXor | BitAnd => {
                if left_primitive == right_primitive {
                    let primitive = left_primitive?;
                    if primitive.is_integer() {
                        return Some(Type::Primitive(primitive));
                    }
                }
                None
            }
            Shl | Shr => {
                // The shift amount may be any integer type; the result takes
                // the type of the left operand (M0.2 §5.5).
                let left_primitive = left_primitive?;
                let right_primitive = right_primitive?;
                if left_primitive.is_integer() && right_primitive.is_integer() {
                    return Some(Type::Primitive(left_primitive));
                }
                None
            }
            Eq | NotEq => {
                if left_primitive.is_some() && right_primitive.is_some() {
                    let a = left_primitive?;
                    let b = right_primitive?;
                    if a == b && a != Primitive::Void {
                        return Some(Type::Primitive(Primitive::Bool));
                    }
                    if a == Primitive::Void && b == Primitive::Void {
                        return Some(Type::Primitive(Primitive::Bool));
                    }
                    return None;
                }
                match (left, right) {
                    (Type::Tuple(a), Type::Tuple(b)) if a.len() == b.len() => {
                        Some(Type::Primitive(Primitive::Bool))
                    }
                    (Type::Named { .. }, Type::Named { .. }) => {
                        Some(Type::Primitive(Primitive::Bool))
                    }
                    (Type::Generic { .. }, Type::Generic { .. }) => {
                        Some(Type::Primitive(Primitive::Bool))
                    }
                    _ => None,
                }
            }
            Lt | LtEq | Gt | GtEq => {
                if let (Type::Named { unit: a, name: an, .. }, Type::Named { unit: b, name: bn, .. }) = (left, right) {
                    if a == b && an == bn && self.payload_free_enum(left) {
                        return Some(Type::Primitive(Primitive::Bool));
                    }
                }
                if left_primitive == right_primitive {
                    let primitive = left_primitive?;
                    if primitive.is_numeric()
                        || primitive == Primitive::Text
                        || primitive == Primitive::Char
                    {
                        return Some(Type::Primitive(Primitive::Bool));
                    }
                }
                None
            }
            And | Or => {
                if left_primitive == Some(Primitive::Bool)
                    && right_primitive == Some(Primitive::Bool)
                {
                    return Some(Type::Primitive(Primitive::Bool));
                }
                None
            }
            In => Some(Type::Primitive(Primitive::Bool)),
            Range | RangeInclusive => None,
        }
    }

    /// Check a call.
    ///
    /// `f[T](args)` is parsed as `Index(Call)`; explicit generic instantiation
    /// is deferred (M0.2 §8), so it degrades to `Unknown` instead of guessing.
    fn check_call(
        &mut self,
        callee: &Expr,
        args: &[Argument],
        span: Span,
        _expected: Option<&Type>,
    ) -> Type {
        if let Expr::Index { base, indices, .. } = callee {
            if indices.iter().all(|index| matches!(index, Expr::Ident(_))) {
                let _ = self.check_expr(base, None);
                for index in indices {
                    let _ = self.check_expr(index, None);
                }
                // Generic instantiation is deferred; no rule may fire on a
                // type it has not resolved.
                return Type::Unknown;
            }
        }

        // Parameter names are needed to validate labels. They are not part
        // of a structural `Type::Function`, so recover them from the original
        // symbol when the callee is a plain identifier.
        let signature = if let Expr::Ident(ident) = callee {
            match self.symbols.lookup(&ident.name) {
                Some(Symbol::Function(signature)) => Some(signature.clone()),
                _ => None,
            }
        } else {
            None
        };
        let param_names = signature
            .as_ref()
            .map(|signature| signature.params.iter().map(|p| p.name.clone()).collect::<Vec<_>>());
        let declared_variadic = signature.as_ref().map(|signature| signature.variadic).unwrap_or(false);

        let callee_type = self.check_expr(callee, None);
        let (params, ret, variadic) = match callee_type {
            Type::Function { params, ret } => (params, *ret, declared_variadic),
            Type::Unknown => {
                for arg in args {
                    let _ = self.check_expr(&arg.value, None);
                }
                return Type::Unknown;
            }
            other => {
                self.error(
                    SemanticErrorCode::InvalidOperands,
                    format!("`{}` is not callable", other.display()),
                    callee.span(),
                );
                for arg in args {
                    let _ = self.check_expr(&arg.value, None);
                }
                return Type::Unknown;
            }
        };

        let has_labels = args.iter().any(|arg| arg.label.is_some());
        let has_positional = args.iter().any(|arg| arg.label.is_none());
        if has_labels && has_positional && !variadic {
            self.error_with_help(
                SemanticErrorCode::ArityMismatch,
                "positional and labeled arguments may not be mixed in one call",
                span,
                "write either `f(a, b)` or `f(first: a, second: b)`",
            );
        }

        if args.len() < params.len() || (!variadic && args.len() > params.len()) {
            self.error(
                SemanticErrorCode::ArityMismatch,
                format!(
                    "this function takes {} argument(s), but {} were given",
                    params.len(),
                    args.len()
                ),
                span,
            );
        }

        let all_labeled = !args.is_empty() && args.iter().all(|arg| arg.label.is_some());
        for (index, arg) in args.iter().enumerate() {
            let position = if all_labeled {
                arg.label.as_ref().and_then(|label| {
                    param_names
                        .as_ref()
                        .and_then(|names| names.iter().position(|name| name == &label.name))
                }).unwrap_or(index)
            } else {
                index
            };
            let expected = params.get(position).map(|param| param.clone());
            if let (Some(label), Some(names)) = (&arg.label, &param_names) {
                if !variadic && !names.iter().any(|name| name == &label.name) {
                    self.error(
                        SemanticErrorCode::UnknownMember,
                        format!("unknown argument label `{}`", label.name),
                        label.span,
                    );
                }
            }
            let capability_kind = variadic
                && index == 0
                && matches!(callee, Expr::Ident(ident) if ident.name == "request");
            if capability_kind {
                self.suppress_unknown_ident += 1;
            }
            let actual = self.check_expr(&arg.value, expected.as_ref());
            if capability_kind {
                self.suppress_unknown_ident -= 1;
            }
            if let Some(expected) = expected {
                if !compatible(&expected, &actual) {
                    self.error(
                        SemanticErrorCode::TypeMismatch,
                        format!(
                            "argument {} has type `{}`, but `{}` was expected",
                            index + 1,
                            actual.display(),
                            expected.display()
                        ),
                        arg.value.span(),
                    );
                }
            }
        }

        ret
    }

    fn check_index(&mut self, base: &Expr, indices: &[Expr], span: Span) -> Type {
        if indices.iter().all(|index| matches!(index, Expr::Ident(_))) {
            let _ = self.check_expr(base, None);
            for index in indices {
                let _ = self.check_expr(index, None);
            }
            return Type::Unknown;
        }
        let base_type = self.check_expr(base, None);
        for index in indices {
            self.check_expr(index, None);
        }
        if indices.len() > 1 && is_collection(&base_type) {
            self.error(
                SemanticErrorCode::InvalidOperands,
                format!("`{}` is not indexable with multiple indices", base_type.display()),
                span,
            );
            return Type::Unknown;
        }
        match &base_type {
            Type::Generic { name, args } if name == "Array" || name == "List" => {
                args.first().cloned().unwrap_or(Type::Unknown)
            }
            Type::Generic { name, args } if name == "Map" => {
                args.get(1).cloned().unwrap_or(Type::Unknown)
            }
            Type::Unknown => Type::Unknown,
            other => {
                self.error(
                    SemanticErrorCode::InvalidOperands,
                    format!("`{}` is not indexable", other.display()),
                    span,
                );
                Type::Unknown
            }
        }
    }

    fn check_member(&mut self, base: &Expr, name: &MemberName, span: Span) -> Type {
        // A tuple element: `.0`, `.1`, …
        if let MemberName::TupleIndex(index) = name {
            let base_type = self.check_expr(base, None);
            return match &base_type {
                Type::Tuple(elements) => match elements.get(*index as usize) {
                    Some(element) => element.clone(),
                    None => {
                        self.error(
                            SemanticErrorCode::UnknownMember,
                            format!(
                                "this tuple has {} element(s); there is no element `{}`",
                                elements.len(),
                                index
                            ),
                            span,
                        );
                        Type::Unknown
                    }
                },
                Type::Unknown => Type::Unknown,
                other => {
                    self.error(
                        SemanticErrorCode::InvalidOperands,
                        format!("`{}` is not a tuple", other.display()),
                        span,
                    );
                    Type::Unknown
                }
            };
        }

        let field = match name {
            MemberName::Ident(ident) => ident,
            MemberName::TupleIndex(_) => unreachable!(),
        };

        // The base may be a namespace rather than a value: an imported unit,
        // an enum type, or a predeclared generic such as `Option`.
        if let Expr::Ident(ident) = base {
            match self.symbols.lookup(&ident.name).cloned() {
                Some(Symbol::Unit(unit)) => {
                    if unit.opaque {
                        // The unit's member surface is not specified yet.
                        return Type::Unknown;
                    }
                    return match unit.members.iter().find(|member| member.name == field.name) {
                        Some(member) => Type::Function {
                            params: member.params.iter().map(|param| param.ty.clone()).collect(),
                            ret: Box::new(member.ret.clone()),
                        },
                        None => {
                            self.error_with_help(
                                SemanticErrorCode::UnknownMember,
                                format!("`{}` has no member `{}`", unit.path, field.name),
                                field.span,
                                "the standard library's API surface is still being specified",
                            );
                            Type::Unknown
                        }
                    };
                }
                Some(Symbol::Type(TypeDecl::Enum(info))) => {
                    let enum_type = Type::Named {
                        unit: info.unit.clone(),
                        name: info.name.clone(),
                        args: Vec::new(),
                    };
                    return match info.variants.iter().find(|v| v.name == field.name) {
                        Some(variant) => {
                            if variant.payload.is_empty() {
                                enum_type
                            } else {
                                Type::Function {
                                    params: variant
                                        .payload
                                        .iter()
                                        .map(|payload| payload.ty.clone())
                                        .collect(),
                                    ret: Box::new(enum_type),
                                }
                            }
                        }
                        None => {
                            self.error(
                                SemanticErrorCode::UnknownMember,
                                format!("enum `{}` has no variant `{}`", info.name, field.name),
                                field.span,
                            );
                            Type::Unknown
                        }
                    };
                }
                Some(Symbol::Type(TypeDecl::Predeclared { name, .. })) => {
                    let constructor = |ret: Type| Type::Function {
                        params: vec![Type::Unknown],
                        ret: Box::new(ret),
                    };
                    return match (name.as_str(), field.name.as_str()) {
                        ("Option", "some") => constructor(Type::Generic {
                            name: "Option".to_string(),
                            args: vec![Type::Unknown],
                        }),
                        ("Option", "none") => {
                            self.error_with_help(
                                SemanticErrorCode::UnknownMember,
                                "`Option.none` is not valid syntax",
                                field.span,
                                "write the `none` keyword literal",
                            );
                            Type::Unknown
                        }
                        ("Result", "ok") => constructor(Type::Generic {
                            name: "Result".to_string(),
                            args: vec![Type::Unknown, Type::Unknown],
                        }),
                        ("Result", "err") => constructor(Type::Generic {
                            name: "Result".to_string(),
                            args: vec![Type::Unknown, Type::Unknown],
                        }),
                        _ => {
                            self.error(
                                SemanticErrorCode::UnknownMember,
                                format!("`{}` has no member `{}`", name, field.name),
                                field.span,
                            );
                            Type::Unknown
                        }
                    };
                }
                _ => {}
            }
        }

        self.suppress_unknown_ident += 1;
        let base_type = self.check_expr(base, None);
        self.suppress_unknown_ident -= 1;
        if base_type.is_unknown() {
            return Type::Unknown;
        }

        if let Some(record) = self.record_of(&base_type) {
            if let Some(field_info) = record.fields.iter().find(|f| f.name == field.name) {
                return field_info.ty.clone();
            }
            if let Some(method) = record.methods.iter().find(|m| m.name == field.name) {
                return Type::Function {
                    params: method.params.iter().map(|param| param.ty.clone()).collect(),
                    ret: Box::new(method.ret.clone()),
                };
            }
            self.error(
                SemanticErrorCode::UnknownMember,
                format!(
                    "record `{}` has no field or method `{}`",
                    record.name, field.name
                ),
                field.span,
            );
            return Type::Unknown;
        }

        if self.enum_of(&base_type).is_some() {
            self.error(
                SemanticErrorCode::UnknownMember,
                format!("`{}` is an enum; use `Enum.Variant`", base_type.display()),
                field.span,
            );
            return Type::Unknown;
        }

        self.error(
            SemanticErrorCode::UnknownMember,
            format!(
                "`{}` has no member `{}`",
                base_type.display(),
                field.name
            ),
            field.span,
        );
        Type::Unknown
    }

    fn check_propagate(&mut self, expr: &Expr, span: Span) -> Type {
        let operand = self.check_expr(expr, None);
        if operand.is_unknown() {
            return Type::Unknown;
        }
        let ok_type = match &operand {
            Type::Generic { name, args } if name == "Option" || name == "Result" => {
                args.first().cloned()
            }
            other => {
                self.error_with_help(
                    SemanticErrorCode::InvalidPropagation,
                    format!("`?` needs an `Option` or `Result`, but this is `{}`", other.display()),
                    span,
                    "the `?` operator propagates an absent value (M0.2 §7.2)",
                );
                return Type::Unknown;
            }
        };

        let return_type = self.current_return.clone().unwrap_or(Type::Unknown);
        let returns_option_or_result = match &return_type {
            Type::Generic { name, .. } => name == "Option" || name == "Result",
            _ => false,
        };
        if !return_type.is_unknown() && !returns_option_or_result {
            self.error_with_help(
                SemanticErrorCode::InvalidPropagation,
                format!(
                    "`?` cannot be used here: this function returns `{}`",
                    return_type.display()
                ),
                span,
                "the `?` operator only works in a function that returns `Option` or `Result`",
            );
            return Type::Unknown;
        }

        ok_type.unwrap_or(Type::Unknown)
    }
}

/// Is this a predeclared collection type?
fn is_collection(ty: &Type) -> bool {
    matches!(
        ty,
        Type::Generic { name, .. }
            if matches!(name.as_str(), "Array" | "List" | "Set" | "Map")
    )
}

/// The span of a symbol, for "declared twice" diagnostics.
fn symbol_span(symbol: &Symbol) -> Span {
    match symbol {
        Symbol::Value(value) => value.span,
        Symbol::Function(function) => function.span,
        Symbol::Type(_) => Span::new(
            tds_lexer::Location::new(1, 1, 0),
            tds_lexer::Location::new(1, 1, 0),
        ),
        Symbol::Unit(unit) => unit.span,
    }
}

/// The dotted spelling of a type path.
fn type_path(path: &[Ident]) -> String {
    path.iter()
        .map(|segment| segment.name.as_str())
        .collect::<Vec<_>>()
        .join(".")
}

/// Look up a primitive by its spelling.
fn primitive_by_name(name: &str) -> Option<Type> {
    Primitive::all()
        .iter()
        .find(|primitive| primitive.name() == name)
        .map(|primitive| Type::Primitive(*primitive))
}

/// Is a conversion from `source` to `target` allowed (M0.2 §6.2)?
fn cast_is_allowed(source: &Type, target: &Type) -> bool {
    if source.is_unknown() || target.is_unknown() {
        return true;
    }
    let (Some(source), Some(target)) = (source.as_primitive(), target.as_primitive()) else {
        return false;
    };
    if source.is_numeric() && target.is_numeric() {
        return true;
    }
    if source == Primitive::Char && target == Primitive::UInt32 {
        return true;
    }
    if source == Primitive::UInt32 && target == Primitive::Char {
        return true;
    }
    if target == Primitive::Dynamic || source == Primitive::Dynamic {
        return true;
    }
    false
}

/// Can this block finish without running a `give`, `stop` or `next`?
///
/// This is an approximation of control-flow completeness, and it is used for
/// one decision only: whether a function may fall off the end (M0.2 §4).
pub fn block_falls_off(block: &Block) -> bool {
    !block_diverges(block)
}

/// Does this block always diverge (end in `give`, `stop`, `next` or an
/// endless loop)?
pub fn block_diverges(block: &Block) -> bool {
    block
        .statements
        .last()
        .map(statement_diverges)
        .unwrap_or(false)
}

fn statement_diverges(stmt: &Stmt) -> bool {
    match stmt {
        Stmt::Give(_) | Stmt::Stop(_) | Stmt::Next(_) => true,
        Stmt::Loop(loop_stmt) => !contains_stop(&loop_stmt.body),
        Stmt::When(when) => match &when.otherwise {
            Some(otherwise) => {
                when.clauses.iter().all(|clause| block_diverges(&clause.body))
                    && block_diverges(otherwise)
            }
            None => false,
        },
        Stmt::Defer(block) | Stmt::Arena(block) | Stmt::Unsafe(block) | Stmt::Block(block) => {
            block_diverges(block)
        }
        _ => false,
    }
}

/// Does this block contain a `stop` that leaves the loop it is in?
fn contains_stop(block: &Block) -> bool {
    block.statements.iter().any(|stmt| match stmt {
        Stmt::Stop(_) => true,
        Stmt::Loop(inner) => contains_stop(&inner.body),
        Stmt::When(when) => {
            when.clauses
                .iter()
                .any(|clause| contains_stop(&clause.body))
                || when
                    .otherwise
                    .as_ref()
                    .map(|otherwise| contains_stop(otherwise))
                    .unwrap_or(false)
        }
        Stmt::While(inner) => contains_stop(&inner.body),
        Stmt::For(inner) => contains_stop(&inner.body),
        Stmt::Each(inner) => contains_stop(&inner.body),
        Stmt::Defer(inner) | Stmt::Arena(inner) | Stmt::Unsafe(inner) | Stmt::Block(inner) => {
            contains_stop(inner)
        }
        _ => false,
    })
}
