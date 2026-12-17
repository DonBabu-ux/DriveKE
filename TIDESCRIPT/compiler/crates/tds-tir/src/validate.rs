use std::collections::HashSet;

use tds_lexer::Span;

use crate::{
    Block, BlockExpr, Expr, ExprKind, Function, FunctionKind, GlobalDecl, Place, Stmt, TirType,
    TirUnit, TypeDecl, TypeDeclKind, ValidationError, ValidationErrorKind, ValueId, FunctionId,
    TypeId, BlockId,
};

pub fn validate_unit(unit: &TirUnit) -> Result<(), ValidationError> {
    let mut type_ids: HashSet<TypeId> = HashSet::new();
    let mut func_ids: HashSet<FunctionId> = HashSet::new();
    let mut value_ids: HashSet<ValueId> = HashSet::new();
    let mut block_ids: HashSet<BlockId> = HashSet::new();

    if unit.name.trim().is_empty() {
        return Err(ValidationError::new(
            ValidationErrorKind::MalformedStructure,
            "compilation unit name must not be empty",
            Some(unit.span),
        ));
    }

    for ty in &unit.types {
        if !type_ids.insert(ty.id) {
            return Err(ValidationError::new(
                ValidationErrorKind::DuplicateTypeId,
                format!("duplicate type id {:?}", ty.id),
                Some(ty.span),
            ));
        }
    }
    // collect function/global ids first
    for g in &unit.globals {
        if !value_ids.insert(g.id) {
            return Err(ValidationError::new(
                ValidationErrorKind::DuplicateValueId,
                format!("duplicate global value id {:?}", g.id),
                Some(g.span),
            ));
        }
    }
    for f in &unit.functions {
        if !func_ids.insert(f.id) {
            return Err(ValidationError::new(
                ValidationErrorKind::DuplicateFunctionId,
                format!("duplicate function id {:?}", f.id),
                Some(f.span),
            ));
        }
    }

    // type declarations
    for ty in &unit.types {
        validate_type_decl(ty, &type_ids)?;
    }
    // globals
    for g in &unit.globals {
        validate_global(g, &type_ids, &func_ids, &value_ids)?;
    }
    // functions
    for f in &unit.functions {
        validate_function(f, &type_ids, &func_ids, &value_ids, &mut block_ids)?;
    }
    Ok(())
}

fn validate_type_decl(decl: &TypeDecl, type_ids: &HashSet<TypeId>) -> Result<(), ValidationError> {
    if decl.name.trim().is_empty() {
        return Err(ValidationError::new(
            ValidationErrorKind::MalformedStructure,
            "type declaration name must not be empty",
            Some(decl.span),
        ));
    }
    match &decl.kind {
        TypeDeclKind::Record(r) => {
            let mut names = HashSet::new();
            for field in &r.fields {
                if !names.insert(field.name.clone()) {
                    return Err(ValidationError::new(
                        ValidationErrorKind::MalformedStructure,
                        format!("duplicate field `{}` in record `{}`", field.name, decl.name),
                        Some(field.span),
                    ));
                }
                validate_tir_type(&field.ty, type_ids, Some(field.span))?;
            }
        }
        TypeDeclKind::Enum(e) => {
            let mut vnames = HashSet::new();
            for v in &e.variants {
                if !vnames.insert(v.name.clone()) {
                    return Err(ValidationError::new(
                        ValidationErrorKind::MalformedStructure,
                        format!("duplicate variant `{}` in enum `{}`", v.name, decl.name),
                        Some(v.span),
                    ));
                }
                let mut fnames = HashSet::new();
                for f in &v.payload {
                    if !fnames.insert(f.name.clone()) {
                        return Err(ValidationError::new(
                            ValidationErrorKind::MalformedStructure,
                            format!("duplicate payload field `{}` in variant `{}.{}`", f.name, decl.name, v.name),
                            Some(f.span),
                        ));
                    }
                    validate_tir_type(&f.ty, type_ids, Some(f.span))?;
                }
            }
        }
        TypeDeclKind::Alias(ty) => validate_tir_type(ty, type_ids, Some(decl.span))?,
        TypeDeclKind::Opaque => {}
    }
    Ok(())
}

fn validate_global(
    g: &GlobalDecl,
    type_ids: &HashSet<TypeId>,
    func_ids: &HashSet<FunctionId>,
    value_ids: &HashSet<ValueId>,
) -> Result<(), ValidationError> {
    if g.name.trim().is_empty() {
        return Err(ValidationError::new(
            ValidationErrorKind::MalformedStructure,
            "global name must not be empty",
            Some(g.span),
        ));
    }
    validate_tir_type(&g.ty, type_ids, Some(g.span))?;
    let scope = Scope::new(value_ids, func_ids, type_ids);
    if let Some(init) = &g.init {
        validate_expr(init, &scope, &mut HashSet::new())?;
    }
    Ok(())
}

fn validate_function(
    f: &Function,
    type_ids: &HashSet<TypeId>,
    func_ids: &HashSet<FunctionId>,
    global_ids: &HashSet<ValueId>,
    block_ids: &mut HashSet<BlockId>,
) -> Result<(), ValidationError> {
    if f.name.trim().is_empty() {
        return Err(ValidationError::new(
            ValidationErrorKind::MalformedStructure,
            "function name must not be empty",
            Some(f.span),
        ));
    }
    let mut local_ids: HashSet<ValueId> = HashSet::new();
    for p in &f.params {
        if !local_ids.insert(p.id) {
            return Err(ValidationError::new(
                ValidationErrorKind::DuplicateValueId,
                format!("duplicate parameter/local value id {:?} in function `{}`", p.id, f.name),
                Some(p.span),
            ));
        }
        if global_ids.contains(&p.id) {
            return Err(ValidationError::new(
                ValidationErrorKind::DuplicateValueId,
                format!("parameter id {:?} collides with a global id in function `{}`", p.id, f.name),
                Some(p.span),
            ));
        }
        validate_tir_type(&p.ty, type_ids, Some(p.span))?;
    }
    for l in &f.locals {
        if !local_ids.insert(l.id) {
            return Err(ValidationError::new(
                ValidationErrorKind::DuplicateValueId,
                format!("duplicate parameter/local value id {:?} in function `{}`", l.id, f.name),
                Some(l.span),
            ));
        }
        if global_ids.contains(&l.id) {
            return Err(ValidationError::new(
                ValidationErrorKind::DuplicateValueId,
                format!("local id {:?} collides with a global id in function `{}`", l.id, f.name),
                Some(l.span),
            ));
        }
        validate_tir_type(&l.ty, type_ids, Some(l.span))?;
    }
    validate_tir_type(&f.return_type, type_ids, Some(f.span))?;

    let mut all_values = global_ids.clone();
    all_values.extend(local_ids.iter().copied());
    let scope = Scope::new(&all_values, func_ids, type_ids);

    match (&f.kind, &f.body) {
        (FunctionKind::Foreign, Some(_)) => {
            return Err(ValidationError::new(
                ValidationErrorKind::MalformedStructure,
                format!("foreign function `{}` must not have a body", f.name),
                Some(f.span),
            ));
        }
        (FunctionKind::Function, None) => {
            return Err(ValidationError::new(
                ValidationErrorKind::MalformedStructure,
                format!("function `{}` is missing a body", f.name),
                Some(f.span),
            ));
        }
        _ => {}
    }

    if let Some(body) = &f.body {
        validate_block(body, &scope, block_ids)?;
    }
    Ok(())
}

struct Scope<'a> {
    values: &'a HashSet<ValueId>,
    funcs: &'a HashSet<FunctionId>,
    types: &'a HashSet<TypeId>,
}
impl<'a> Scope<'a> {
    fn new(values: &'a HashSet<ValueId>, funcs: &'a HashSet<FunctionId>, types: &'a HashSet<TypeId>) -> Self {
        Self { values, funcs, types }
    }
}

fn validate_block(block: &Block, scope: &Scope<'_>, block_ids: &mut HashSet<BlockId>) -> Result<(), ValidationError> {
    if !block_ids.insert(block.id) {
        return Err(ValidationError::new(
            ValidationErrorKind::DuplicateBlockId,
            format!("duplicate block id {:?}", block.id),
            Some(block.span),
        ));
    }
    for stmt in &block.stmts {
        validate_stmt(stmt, scope, block_ids)?;
    }
    Ok(())
}

fn validate_block_expr(block: &BlockExpr, scope: &Scope<'_>, block_ids: &mut HashSet<BlockId>) -> Result<(), ValidationError> {
    // BlockExpr has no BlockId; statements are validated in context.
    for stmt in &block.stmts {
        validate_stmt(stmt, scope, block_ids)?;
    }
    if let Some(tail) = &block.tail {
        validate_expr(tail, scope, block_ids)?;
    }
    Ok(())
}

fn validate_stmt(stmt: &Stmt, scope: &Scope<'_>, block_ids: &mut HashSet<BlockId>) -> Result<(), ValidationError> {
    match stmt {
        Stmt::Let { local, value, span } => {
            if !scope.values.contains(local) {
                return Err(ValidationError::new(
                    ValidationErrorKind::UnknownValueId,
                    format!("let references unknown local value id {:?}", local),
                    Some(*span),
                ));
            }
            validate_expr(value, scope, block_ids)?;
        }
        Stmt::Assign { target, value, span: _ } => {
            validate_place(target, scope, block_ids)?;
            validate_expr(value, scope, block_ids)?;
        }
        Stmt::Expr { expr, .. } => validate_expr(expr, scope, block_ids)?,
        Stmt::Return { value, .. } => {
            if let Some(v) = value { validate_expr(v, scope, block_ids)?; }
        }
        Stmt::If { cond, then_block, else_block, .. } => {
            validate_expr(cond, scope, block_ids)?;
            validate_block(then_block, scope, block_ids)?;
            if let Some(b) = else_block { validate_block(b, scope, block_ids)?; }
        }
        Stmt::While { cond, body, .. } => {
            validate_expr(cond, scope, block_ids)?;
            validate_block(body, scope, block_ids)?;
        }
        Stmt::Loop { body, .. } => validate_block(body, scope, block_ids)?,
        Stmt::For { binding, iterable, body, span, .. } => {
            if !scope.values.contains(binding) {
                return Err(ValidationError::new(
                    ValidationErrorKind::UnknownValueId,
                    format!("for-loop binding references unknown value id {:?}", binding),
                    Some(*span),
                ));
            }
            validate_expr(iterable, scope, block_ids)?;
            validate_block(body, scope, block_ids)?;
        }
        Stmt::Break { .. } | Stmt::Continue { .. } | Stmt::Opaque { .. } => {}
        Stmt::Block { block, .. } => validate_block(block, scope, block_ids)?,
    }
    Ok(())
}

fn validate_place(place: &Place, scope: &Scope<'_>, block_ids: &mut HashSet<BlockId>) -> Result<(), ValidationError> {
    match place {
        Place::Local { id, span } | Place::Global { id, span } => {
            if !scope.values.contains(id) {
                return Err(ValidationError::new(
                    ValidationErrorKind::UnknownValueId,
                    format!("place references unknown value id {:?}", id),
                    Some(*span),
                ));
            }
        }
        Place::Field { base, .. } => validate_expr(base, scope, block_ids)?,
        Place::Index { base, index, .. } => {
            validate_expr(base, scope, block_ids)?;
            validate_expr(index, scope, block_ids)?;
        }
        Place::Deref { base, .. } => validate_expr(base, scope, block_ids)?,
    }
    Ok(())
}

fn validate_expr(expr: &Expr, scope: &Scope<'_>, block_ids: &mut HashSet<BlockId>) -> Result<(), ValidationError> {
    validate_tir_type(&expr.ty, scope.types, Some(expr.span))?;
    match &expr.kind {
        ExprKind::Local(id) | ExprKind::Global(id) => {
            if !scope.values.contains(id) {
                return Err(ValidationError::new(
                    ValidationErrorKind::UnknownValueId,
                    format!("expression references unknown value id {:?}", id),
                    Some(expr.span),
                ));
            }
        }
        ExprKind::Function(id) => {
            if !scope.funcs.contains(id) {
                return Err(ValidationError::new(
                    ValidationErrorKind::UnknownFunctionId,
                    format!("expression references unknown function id {:?}", id),
                    Some(expr.span),
                ));
            }
        }
        ExprKind::Unary { expr: inner, .. } => validate_expr(inner, scope, block_ids)?,
        ExprKind::Binary { left, right, .. } => { validate_expr(left, scope, block_ids)?; validate_expr(right, scope, block_ids)?; }
        ExprKind::Cast { expr: inner, target } => {
            validate_expr(inner, scope, block_ids)?;
            validate_tir_type(target, scope.types, Some(expr.span))?;
        }
        ExprKind::Call { callee, args } => {
            validate_expr(callee, scope, block_ids)?;
            for a in args { validate_expr(a, scope, block_ids)?; }
        }
        ExprKind::Field { base, .. } => validate_expr(base, scope, block_ids)?,
        ExprKind::Index { base, index } => { validate_expr(base, scope, block_ids)?; validate_expr(index, scope, block_ids)?; }
        ExprKind::Tuple { items } | ExprKind::Array { items } => {
            for i in items { validate_expr(i, scope, block_ids)?; }
        }
        ExprKind::Range { start, end, .. } => { validate_expr(start, scope, block_ids)?; validate_expr(end, scope, block_ids)?; }
        ExprKind::If { cond, then_value, else_value } => {
            validate_expr(cond, scope, block_ids)?; validate_expr(then_value, scope, block_ids)?; validate_expr(else_value, scope, block_ids)?;
        }
        ExprKind::Block { block } => validate_block_expr(block, scope, block_ids)?,
        ExprKind::IntLiteral(_) | ExprKind::FloatLiteral(_) | ExprKind::BoolLiteral(_)
        | ExprKind::TextLiteral(_) | ExprKind::CharLiteral(_) | ExprKind::NoneLiteral
        | ExprKind::UnitLiteral | ExprKind::Opaque { .. } => {}
    }
    Ok(())
}

fn validate_tir_type(ty: &TirType, type_ids: &HashSet<TypeId>, span: Option<Span>) -> Result<(), ValidationError> {
    match ty {
        TirType::Record(id) | TirType::Enum(id) => {
            if !type_ids.contains(id) {
                return Err(ValidationError::new(
                    ValidationErrorKind::UnknownTypeId,
                    format!("type references unknown type id {:?}", id),
                    span,
                ));
            }
        }
        TirType::Array(inner) | TirType::Ref { inner, .. } => validate_tir_type(inner, type_ids, span)?,
        TirType::Tuple(items) => { for i in items { validate_tir_type(i, type_ids, span)?; } }
        TirType::Function { params, ret } => {
            for p in params { validate_tir_type(p, type_ids, span)?; }
            validate_tir_type(ret, type_ids, span)?;
        }
        TirType::Named { args, .. } => { for a in args { validate_tir_type(a, type_ids, span)?; } }
        TirType::Unit | TirType::Bool | TirType::Int(_) | TirType::UInt(_) | TirType::Float(_)
        | TirType::Text | TirType::Char | TirType::GenericParam(_) | TirType::Opaque(_) | TirType::Unknown => {}
    }
    Ok(())
}
