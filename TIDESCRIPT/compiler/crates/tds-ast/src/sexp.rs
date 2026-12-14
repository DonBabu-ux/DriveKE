//! A compact s-expression rendering of the AST.
//!
//! Used by `tide emit ast` so that the parsed tree can be inspected without
//! a debugger. The rendering is a *view* of the AST, not a second
//! representation of it: nothing here is part of the language.

use crate::*;

/// Render a whole unit as an s-expression.
pub fn render(unit: &Unit) -> String {
    let mut out = String::new();
    out.push_str("(unit");
    for segment in &unit.path {
        out.push(' ');
        out.push_str(&segment.name);
    }
    out.push('\n');

    for import in &unit.imports {
        out.push_str("  (import");
        for segment in &import.path {
            out.push(' ');
            out.push_str(&segment.name);
        }
        if let Some(alias) = &import.alias {
            out.push_str(" as ");
            out.push_str(&alias.name);
        }
        out.push_str(")\n");
    }

    for item in &unit.items {
        render_item(item, 1, &mut out);
    }
    out.push_str(")\n");
    out
}

fn indent(level: usize, out: &mut String) {
    for _ in 0..level {
        out.push_str("  ");
    }
}

fn render_item(item: &Item, level: usize, out: &mut String) {
    indent(level, out);
    match item {
        Item::Fn(decl) => {
            out.push_str("(fn");
            if decl.visibility == Visibility::Open {
                out.push_str(" open");
            }
            if decl.is_unsafe {
                out.push_str(" unsafe");
            }
            out.push(' ');
            out.push_str(&decl.name.name);
            render_type_params(&decl.type_params, out);
            out.push('\n');
            for param in &decl.params {
                indent(level + 1, out);
                out.push_str(&format!("(param {} ", param.name.name));
                render_type(&param.ty, out);
                out.push_str(")\n");
            }
            if let Some(ty) = &decl.return_type {
                indent(level + 1, out);
                out.push_str("-> ");
                render_type(ty, out);
                out.push('\n');
            }
            if let Some(effects) = &decl.effects {
                indent(level + 1, out);
                out.push_str("(effect");
                for effect in &effects.effects {
                    out.push(' ');
                    out.push_str(&join_path(&effect.path));
                }
                out.push_str(")\n");
            }
            render_block(&decl.body, level + 1, out);
            indent(level, out);
            out.push_str(")\n");
        }
        Item::Const(decl) => {
            out.push_str("(const");
            if decl.visibility == Visibility::Open {
                out.push_str(" open");
            }
            out.push(' ');
            out.push_str(&decl.name.name);
            out.push_str(" : ");
            render_type(&decl.ty, out);
            out.push_str(" = ");
            render_expr(&decl.init, out);
            out.push_str(")\n");
        }
        Item::Var(decl) => {
            out.push_str("(var");
            if decl.visibility == Visibility::Open {
                out.push_str(" open");
            }
            out.push(' ');
            out.push_str(&decl.name.name);
            out.push_str(" : ");
            render_type(&decl.ty, out);
            out.push_str(" = ");
            render_expr(&decl.init, out);
            out.push_str(")\n");
        }
        Item::TypeAlias(decl) => {
            out.push_str("(type-alias");
            if decl.visibility == Visibility::Open {
                out.push_str(" open");
            }
            out.push(' ');
            out.push_str(&decl.name.name);
            render_type_params(&decl.type_params, out);
            out.push_str(" = ");
            render_type(&decl.target, out);
            out.push_str(")\n");
        }
        Item::Record(decl) => {
            out.push_str("(record");
            if decl.visibility == Visibility::Open {
                out.push_str(" open");
            }
            out.push(' ');
            out.push_str(&decl.name.name);
            render_type_params(&decl.type_params, out);
            out.push('\n');
            for member in &decl.members {
                match member {
                    RecordMember::Field(field) => {
                        indent(level + 1, out);
                        out.push_str("(field");
                        if field.mutable {
                            out.push_str(" var");
                        }
                        out.push(' ');
                        out.push_str(&field.name.name);
                        out.push_str(" : ");
                        render_type(&field.ty, out);
                        if let Some(default) = &field.default {
                            out.push_str(" = ");
                            render_expr(default, out);
                        }
                        out.push_str(")\n");
                    }
                    RecordMember::Method(method) => {
                        render_item(&Item::Fn(method.clone()), level + 1, out);
                    }
                }
            }
            indent(level, out);
            out.push_str(")\n");
        }
        Item::Enum(decl) => {
            out.push_str("(enum");
            if decl.visibility == Visibility::Open {
                out.push_str(" open");
            }
            out.push(' ');
            out.push_str(&decl.name.name);
            render_type_params(&decl.type_params, out);
            out.push('\n');
            for variant in &decl.variants {
                indent(level + 1, out);
                out.push_str(&format!("(case {}", variant.name.name));
                for payload in &variant.payload {
                    out.push_str(&format!(" ({} ", payload.name.name));
                    render_type(&payload.ty, out);
                    out.push(')');
                }
                out.push_str(")\n");
            }
            for method in &decl.methods {
                render_item(&Item::Fn(method.clone()), level + 1, out);
            }
            indent(level, out);
            out.push_str(")\n");
        }
        Item::Security(decl) => {
            out.push_str(&format!("(security {}\n", decl.name.name));
            for clause in &decl.clauses {
                indent(level + 1, out);
                match clause {
                    SecurityClause::Default { decision, .. } => out.push_str(&format!(
                        "(default {})\n",
                        match decision {
                            DefaultDecision::Allow => "allow",
                            DefaultDecision::Deny => "deny",
                        }
                    )),
                    SecurityClause::Permission {
                        decision,
                        path,
                        params,
                        ..
                    } => {
                        out.push_str(&format!(
                            "({} {}",
                            match decision {
                                PermissionDecision::Allow => "allow",
                                PermissionDecision::Deny => "deny",
                            },
                            join_path(path)
                        ));
                        for param in params {
                            out.push_str(&format!(" ({} ", param.name.name));
                            render_literal(&param.value, out);
                            out.push(')');
                        }
                        out.push_str(")\n");
                    }
                }
            }
            indent(level, out);
            out.push_str(")\n");
        }
        Item::Foreign(decl) => {
            out.push_str("(foreign-fn ");
            out.push_str(&decl.name.name);
            for param in &decl.params {
                out.push_str(&format!(" ({} ", param.name.name));
                render_type(&param.ty, out);
                out.push(')');
            }
            if let Some(ty) = &decl.return_type {
                out.push_str(" -> ");
                render_type(ty, out);
            }
            if let Some(library) = &decl.library {
                out.push_str(&format!(" from \"{}\"", library));
            }
            out.push_str(")\n");
        }
    }
}

fn render_type_params(params: &[Ident], out: &mut String) {
    if params.is_empty() {
        return;
    }
    out.push_str(" [");
    for (index, param) in params.iter().enumerate() {
        if index > 0 {
            out.push_str(", ");
        }
        out.push_str(&param.name);
    }
    out.push(']');
}

fn join_path(path: &[Ident]) -> String {
    path.iter()
        .map(|segment| segment.name.as_str())
        .collect::<Vec<_>>()
        .join(".")
}

fn render_type(ty: &TypeExpr, out: &mut String) {
    match ty {
        TypeExpr::Named { path, args, .. } => {
            out.push_str(&join_path(path));
            if !args.is_empty() {
                out.push('[');
                for (index, arg) in args.iter().enumerate() {
                    if index > 0 {
                        out.push_str(", ");
                    }
                    render_type(arg, out);
                }
                out.push(']');
            }
        }
        TypeExpr::Tuple { elements, .. } => {
            out.push('(');
            for (index, element) in elements.iter().enumerate() {
                if index > 0 {
                    out.push_str(", ");
                }
                render_type(element, out);
            }
            out.push(')');
        }
        TypeExpr::Fn {
            params, return_type, ..
        } => {
            out.push_str("fn(");
            for (index, param) in params.iter().enumerate() {
                if index > 0 {
                    out.push_str(", ");
                }
                render_type(param, out);
            }
            out.push(')');
            if let Some(return_type) = return_type {
                out.push_str(" -> ");
                render_type(return_type, out);
            }
        }
        TypeExpr::Paren { inner, .. } => {
            out.push('(');
            render_type(inner, out);
            out.push(')');
        }
    }
}

fn render_literal(literal: &Literal, out: &mut String) {
    match literal {
        Literal::Int { value, .. } => out.push_str(value),
        Literal::Float { value, .. } => out.push_str(value),
        Literal::Text { value, .. } => out.push_str(&format!("\"{}\"", value)),
        Literal::Char { value, .. } => out.push_str(&format!("'{}'", value)),
        Literal::Bool { value, .. } => out.push_str(&format!("{}", value)),
        Literal::None { .. } => out.push_str("none"),
    }
}

fn render_block(block: &Block, level: usize, out: &mut String) {
    indent(level, out);
    out.push_str("(block\n");
    for statement in &block.statements {
        render_stmt(statement, level + 1, out);
    }
    indent(level, out);
    out.push_str(")\n");
}

fn render_stmt(statement: &Stmt, level: usize, out: &mut String) {
    indent(level, out);
    match statement {
        Stmt::LocalVar(binding) => {
            out.push_str("(local-var ");
            out.push_str(&binding.name.name);
            if let Some(ty) = &binding.ty {
                out.push_str(" : ");
                render_type(ty, out);
            }
            out.push_str(" = ");
            render_expr(&binding.init, out);
            out.push_str(")\n");
        }
        Stmt::LocalConst(binding) => {
            out.push_str("(local-const ");
            out.push_str(&binding.name.name);
            if let Some(ty) = &binding.ty {
                out.push_str(" : ");
                render_type(ty, out);
            }
            out.push_str(" = ");
            render_expr(&binding.init, out);
            out.push_str(")\n");
        }
        Stmt::Assign(assign) => {
            out.push_str("(assign ");
            render_expr(&assign.target, out);
            out.push(' ');
            out.push_str(assign.op.as_str());
            out.push(' ');
            render_expr(&assign.value, out);
            out.push_str(")\n");
        }
        Stmt::Expr(expr_stmt) => {
            out.push_str("(expr ");
            render_expr(&expr_stmt.expr, out);
            out.push_str(")\n");
        }
        Stmt::Give(give) => {
            out.push_str("(give");
            if let Some(value) = &give.value {
                out.push(' ');
                render_expr(value, out);
            }
            out.push_str(")\n");
        }
        Stmt::Stop(_) => out.push_str("(stop)\n"),
        Stmt::Next(_) => out.push_str("(next)\n"),
        Stmt::When(when) => {
            out.push_str("(when\n");
            for clause in &when.clauses {
                indent(level + 1, out);
                out.push_str("(if ");
                render_expr(&clause.condition, out);
                out.push('\n');
                render_block(&clause.body, level + 2, out);
                indent(level + 1, out);
                out.push_str(")\n");
            }
            if let Some(otherwise) = &when.otherwise {
                indent(level + 1, out);
                out.push_str("(otherwise\n");
                render_block(otherwise, level + 2, out);
                indent(level + 1, out);
                out.push_str(")\n");
            }
            indent(level, out);
            out.push_str(")\n");
        }
        Stmt::While(while_stmt) => {
            out.push_str("(while ");
            render_expr(&while_stmt.condition, out);
            out.push('\n');
            render_block(&while_stmt.body, level + 1, out);
            indent(level, out);
            out.push_str(")\n");
        }
        Stmt::Loop(loop_stmt) => {
            out.push_str("(loop\n");
            render_block(&loop_stmt.body, level + 1, out);
            indent(level, out);
            out.push_str(")\n");
        }
        Stmt::For(for_stmt) => {
            out.push_str(&format!("(for {} ", for_stmt.binding.name));
            render_expr(&for_stmt.iterable, out);
            out.push('\n');
            render_block(&for_stmt.body, level + 1, out);
            indent(level, out);
            out.push_str(")\n");
        }
        Stmt::Each(each_stmt) => {
            out.push_str(&format!("(each {} ", each_stmt.binding.name));
            render_expr(&each_stmt.iterable, out);
            out.push('\n');
            render_block(&each_stmt.body, level + 1, out);
            indent(level, out);
            out.push_str(")\n");
        }
        Stmt::Defer(block) => {
            out.push_str("(defer\n");
            render_block(block, level + 1, out);
            indent(level, out);
            out.push_str(")\n");
        }
        Stmt::Arena(block) => {
            out.push_str("(arena\n");
            render_block(block, level + 1, out);
            indent(level, out);
            out.push_str(")\n");
        }
        Stmt::Block(block) => {
            out.push_str("(do\n");
            render_block(block, level + 1, out);
            indent(level, out);
            out.push_str(")\n");
        }
        Stmt::Unsafe(block) => {
            out.push_str("(unsafe\n");
            render_block(block, level + 1, out);
            indent(level, out);
            out.push_str(")\n");
        }
    }
}

fn render_expr(expr: &Expr, out: &mut String) {
    match expr {
        Expr::Ident(ident) => out.push_str(&ident.name),
        Expr::IntLiteral { value, .. } => out.push_str(value),
        Expr::FloatLiteral { value, .. } => out.push_str(value),
        Expr::TextLiteral { value, .. } => out.push_str(&format!("\"{}\"", value)),
        Expr::CharLiteral { value, .. } => out.push_str(&format!("'{}'", value)),
        Expr::BoolLiteral { value, .. } => out.push_str(&format!("{}", value)),
        Expr::NoneLiteral { .. } => out.push_str("none"),
        Expr::Unit { .. } => out.push_str("()"),
        Expr::Tuple { elements, .. } => {
            out.push('(');
            for (index, element) in elements.iter().enumerate() {
                if index > 0 {
                    out.push_str(", ");
                }
                render_expr(element, out);
            }
            out.push(')');
        }
        Expr::Paren { inner, .. } => {
            out.push('(');
            render_expr(inner, out);
            out.push(')');
        }
        Expr::Array { elements, .. } => {
            out.push('[');
            for (index, element) in elements.iter().enumerate() {
                if index > 0 {
                    out.push_str(", ");
                }
                render_expr(element, out);
            }
            out.push(']');
        }
        Expr::FnLiteral(literal) => {
            out.push_str("(fn-literal");
            for param in &literal.params {
                out.push_str(&format!(" ({} ", param.name.name));
                render_type(&param.ty, out);
                out.push(')');
            }
            out.push('\n');
            render_block(&literal.body, 1, out);
            out.push(')');
        }
        Expr::When(when) => {
            out.push_str("(when-expr");
            for branch in &when.branches {
                out.push_str(" (");
                if let Some(condition) = &branch.condition {
                    render_expr(condition, out);
                    out.push(' ');
                }
                render_expr(&branch.value, out);
                out.push(')');
            }
            out.push(')');
        }
        Expr::Allocation { tier, target, .. } => {
            out.push_str(match tier {
                AllocationTier::Shared => "(shared ",
                AllocationTier::Managed => "(managed ",
            });
            render_expr(target, out);
            out.push(')');
        }
        Expr::Unary { op, operand, .. } => {
            out.push_str(&format!("({} ", op.as_str()));
            render_expr(operand, out);
            out.push(')');
        }
        Expr::Binary { op, left, right, .. } => {
            out.push_str(&format!("({} ", op.as_str()));
            render_expr(left, out);
            out.push(' ');
            render_expr(right, out);
            out.push(')');
        }
        Expr::Borrow {
            mutable, operand, ..
        } => {
            out.push_str(if *mutable { "(&mut " } else { "(& " });
            render_expr(operand, out);
            out.push(')');
        }
        Expr::Cast { expr, ty, .. } => {
            out.push_str("(as ");
            render_expr(expr, out);
            out.push(' ');
            render_type(ty, out);
            out.push(')');
        }
        Expr::Call { callee, args, .. } => {
            out.push('(');
            render_expr(callee, out);
            for arg in args {
                out.push(' ');
                if let Some(label) = &arg.label {
                    out.push_str(&format!("{}: ", label.name));
                }
                render_expr(&arg.value, out);
            }
            out.push(')');
        }
        Expr::Index { base, indices, .. } => {
            render_expr(base, out);
            out.push('[');
            for (index, argument) in indices.iter().enumerate() {
                if index > 0 {
                    out.push_str(", ");
                }
                render_expr(argument, out);
            }
            out.push(']');
        }
        Expr::Member { base, name, .. } => {
            render_expr(base, out);
            out.push('.');
            match name {
                MemberName::Ident(ident) => out.push_str(&ident.name),
                MemberName::TupleIndex(index) => out.push_str(&index.to_string()),
            }
        }
        Expr::Propagate { expr, .. } => {
            out.push('(');
            render_expr(expr, out);
            out.push_str("?)");
        }
    }
}
