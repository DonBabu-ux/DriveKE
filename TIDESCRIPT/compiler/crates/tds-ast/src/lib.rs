//! `tds-ast` — the TideScript abstract syntax tree (milestone M2).
//!
//! One node type per production of `specification/GRAMMAR.ebnf`, and **every
//! node carries a `Span`**, so diagnostics, LSP ranges (M5) and documentation
//! extraction can all use it (see `specification/COMPILER_READINESS.md` §3–4).
//!
//! This crate is pure data: it contains no parsing logic, no typing, and no
//! evaluation. A node existing here means only that the source was
//! *syntactically* well-formed — nothing more.

use tds_lexer::Span;

/// A compact s-expression rendering of the AST (used by `tide emit ast`).
pub mod sexp;

/// A source name.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Ident {
    pub span: Span,
    pub name: String,
}

impl Ident {
    pub fn new(span: Span, name: impl Into<String>) -> Self {
        Ident {
            span,
            name: name.into(),
        }
    }
}

/// Visibility of an item (D5): unit-private by default, `open` to export.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Visibility {
    Private,
    Open,
}

/// A parsed unit file — the root of the AST.
#[derive(Clone, Debug, PartialEq)]
pub struct Unit {
    pub span: Span,
    /// The unit path, e.g. `app.main`.
    pub path: Vec<Ident>,
    pub imports: Vec<Import>,
    pub items: Vec<Item>,
    /// Doc comments (`///`) that preceded this unit.
    pub docs: Vec<String>,
}

/// A `bring` import (D79: whole-unit imports only).
#[derive(Clone, Debug, PartialEq)]
pub struct Import {
    pub span: Span,
    pub path: Vec<Ident>,
    pub alias: Option<Ident>,
}

/// A top-level item.
#[derive(Clone, Debug, PartialEq)]
pub enum Item {
    Fn(FnDecl),
    Const(ConstDecl),
    Var(VarDecl),
    Record(RecordDecl),
    Enum(EnumDecl),
    TypeAlias(TypeAliasDecl),
    Security(SecurityDecl),
    Foreign(ForeignDecl),
}

/// A function declaration (`fn`) or a record/enum method.
#[derive(Clone, Debug, PartialEq)]
pub struct FnDecl {
    pub span: Span,
    pub visibility: Visibility,
    /// `unsafe fn` (D39).
    pub is_unsafe: bool,
    pub name: Ident,
    pub type_params: Vec<Ident>,
    pub params: Vec<Param>,
    pub return_type: Option<TypeExpr>,
    /// An explicit effect list (D52). Methods have none.
    pub effects: Option<EffectList>,
    pub body: Block,
    pub docs: Vec<String>,
}

/// A function parameter: `name: Type`.
#[derive(Clone, Debug, PartialEq)]
pub struct Param {
    pub span: Span,
    pub name: Ident,
    pub ty: TypeExpr,
}

/// A declared effect set: `effect a.b, c.d` (D52).
#[derive(Clone, Debug, PartialEq)]
pub struct EffectList {
    pub span: Span,
    pub effects: Vec<EffectRef>,
}

/// A dotted effect reference, e.g. `filesystem.read`.
#[derive(Clone, Debug, PartialEq)]
pub struct EffectRef {
    pub span: Span,
    pub path: Vec<Ident>,
}

/// A unit-level `const` binding.
#[derive(Clone, Debug, PartialEq)]
pub struct ConstDecl {
    pub span: Span,
    pub visibility: Visibility,
    pub name: Ident,
    pub ty: TypeExpr,
    pub init: Expr,
    pub docs: Vec<String>,
}

/// A unit-level `var` binding.
#[derive(Clone, Debug, PartialEq)]
pub struct VarDecl {
    pub span: Span,
    pub visibility: Visibility,
    pub name: Ident,
    pub ty: TypeExpr,
    pub init: Expr,
    pub docs: Vec<String>,
}

/// A transparent type alias (D81).
#[derive(Clone, Debug, PartialEq)]
pub struct TypeAliasDecl {
    pub span: Span,
    pub visibility: Visibility,
    pub name: Ident,
    pub type_params: Vec<Ident>,
    pub target: TypeExpr,
    pub docs: Vec<String>,
}

/// A record declaration.
#[derive(Clone, Debug, PartialEq)]
pub struct RecordDecl {
    pub span: Span,
    pub visibility: Visibility,
    pub name: Ident,
    pub type_params: Vec<Ident>,
    pub members: Vec<RecordMember>,
    pub docs: Vec<String>,
}

/// A record member: a field or a method.
#[derive(Clone, Debug, PartialEq)]
pub enum RecordMember {
    Field(FieldDecl),
    Method(FnDecl),
}

/// A record field. A bare field is immutable; `var` makes it mutable (D20).
#[derive(Clone, Debug, PartialEq)]
pub struct FieldDecl {
    pub span: Span,
    pub mutable: bool,
    pub name: Ident,
    pub ty: TypeExpr,
    pub default: Option<Expr>,
    pub docs: Vec<String>,
}

/// An enum declaration.
#[derive(Clone, Debug, PartialEq)]
pub struct EnumDecl {
    pub span: Span,
    pub visibility: Visibility,
    pub name: Ident,
    pub type_params: Vec<Ident>,
    pub variants: Vec<EnumVariant>,
    pub methods: Vec<FnDecl>,
    pub docs: Vec<String>,
}

/// An enum variant. Payloads are named only (D7).
#[derive(Clone, Debug, PartialEq)]
pub struct EnumVariant {
    pub span: Span,
    pub name: Ident,
    pub payload: Vec<NamedPayload>,
    pub docs: Vec<String>,
}

/// A named payload field of an enum variant.
#[derive(Clone, Debug, PartialEq)]
pub struct NamedPayload {
    pub span: Span,
    pub name: Ident,
    pub ty: TypeExpr,
}

/// A `security` declaration — a policy, **not** an OS grant (D43).
#[derive(Clone, Debug, PartialEq)]
pub struct SecurityDecl {
    pub span: Span,
    pub name: Ident,
    pub clauses: Vec<SecurityClause>,
    pub docs: Vec<String>,
}

/// One clause of a security policy.
#[derive(Clone, Debug, PartialEq)]
pub enum SecurityClause {
    Default {
        span: Span,
        decision: DefaultDecision,
    },
    Permission {
        span: Span,
        decision: PermissionDecision,
        path: Vec<Ident>,
        params: Vec<CapabilityParam>,
    },
}

/// `default allow` / `default deny`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DefaultDecision {
    Allow,
    Deny,
}

/// `allow` / `deny`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PermissionDecision {
    Allow,
    Deny,
}

/// A capability parameter, e.g. `path "./data/"`. Values are literals only (D78).
#[derive(Clone, Debug, PartialEq)]
pub struct CapabilityParam {
    pub span: Span,
    pub name: Ident,
    pub value: Literal,
}

/// A `foreign fn` declaration (D49) — implicitly unsafe, unit-level only.
#[derive(Clone, Debug, PartialEq)]
pub struct ForeignDecl {
    pub span: Span,
    pub name: Ident,
    pub params: Vec<Param>,
    pub return_type: Option<TypeExpr>,
    /// The native library named by `from "…"`.
    pub library: Option<String>,
    pub docs: Vec<String>,
}

/// A block of statements (`do … end`).
#[derive(Clone, Debug, PartialEq)]
pub struct Block {
    pub span: Span,
    pub statements: Vec<Stmt>,
}

/// A statement.
#[derive(Clone, Debug, PartialEq)]
pub enum Stmt {
    /// `var name [: Type] := expr;`
    LocalVar(LocalBinding),
    /// `const name [: Type] := expr;`
    LocalConst(LocalBinding),
    /// `lvalue = expr;` (and the compound forms).
    Assign(AssignStmt),
    /// An expression statement.
    Expr(ExprStmt),
    /// `give expr;`
    Give(GiveStmt),
    /// `stop;`
    Stop(Span),
    /// `next;`
    Next(Span),
    /// A `when` / `otherwise` chain (one `end`, D3).
    When(WhenStmt),
    /// `while cond do … end`
    While(WhileStmt),
    /// `loop do … end`
    Loop(LoopStmt),
    /// `for i in expr do … end`
    For(ForStmt),
    /// `each item in expr do … end` (D21)
    Each(EachStmt),
    /// `defer do … end` (D37)
    Defer(Block),
    /// `arena do … end` (D38)
    Arena(Block),
    /// A nested `do … end` block.
    Block(Block),
    /// `unsafe do … end` (D39)
    Unsafe(Block),
}

/// A local binding declaration.
#[derive(Clone, Debug, PartialEq)]
pub struct LocalBinding {
    pub span: Span,
    pub name: Ident,
    /// The annotation is optional for local bindings (D2).
    pub ty: Option<TypeExpr>,
    pub init: Expr,
}

/// An assignment statement. Assignment is never an expression (D1).
#[derive(Clone, Debug, PartialEq)]
pub struct AssignStmt {
    pub span: Span,
    pub op: AssignOp,
    pub target: Expr,
    pub value: Expr,
}

/// The assignment operators.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AssignOp {
    Assign,
    Add,
    Sub,
    Mul,
    Div,
    Rem,
}

impl AssignOp {
    pub fn as_str(self) -> &'static str {
        match self {
            AssignOp::Assign => "=",
            AssignOp::Add => "+=",
            AssignOp::Sub => "-=",
            AssignOp::Mul => "*=",
            AssignOp::Div => "/=",
            AssignOp::Rem => "%=",
        }
    }

    /// The arithmetic operator behind a compound assignment, or `None` for
    /// plain assignment.
    pub fn as_op(self) -> BinaryOp {
        match self {
            AssignOp::Assign => BinaryOp::Add,
            AssignOp::Add => BinaryOp::Add,
            AssignOp::Sub => BinaryOp::Sub,
            AssignOp::Mul => BinaryOp::Mul,
            AssignOp::Div => BinaryOp::Div,
            AssignOp::Rem => BinaryOp::Rem,
        }
    }
}

/// An expression statement.
#[derive(Clone, Debug, PartialEq)]
pub struct ExprStmt {
    pub span: Span,
    pub expr: Expr,
}

/// A `give` statement. The value is optional (`give;`).
#[derive(Clone, Debug, PartialEq)]
pub struct GiveStmt {
    pub span: Span,
    pub value: Option<Expr>,
}

/// A `when` statement chain: clauses plus an optional `otherwise` branch.
#[derive(Clone, Debug, PartialEq)]
pub struct WhenStmt {
    pub span: Span,
    /// The `when` clauses, in source order.
    pub clauses: Vec<WhenClause>,
    /// The `otherwise` branch, if present.
    pub otherwise: Option<Block>,
}

/// One `when` clause.
#[derive(Clone, Debug, PartialEq)]
pub struct WhenClause {
    pub span: Span,
    pub condition: Expr,
    pub body: Block,
}

/// A `while` statement.
#[derive(Clone, Debug, PartialEq)]
pub struct WhileStmt {
    pub span: Span,
    pub condition: Expr,
    pub body: Block,
}

/// A `loop` statement.
#[derive(Clone, Debug, PartialEq)]
pub struct LoopStmt {
    pub span: Span,
    pub body: Block,
}

/// A `for` statement — numeric range iteration.
#[derive(Clone, Debug, PartialEq)]
pub struct ForStmt {
    pub span: Span,
    pub binding: Ident,
    pub iterable: Expr,
    pub body: Block,
}

/// An `each` statement — collection iteration (D21).
#[derive(Clone, Debug, PartialEq)]
pub struct EachStmt {
    pub span: Span,
    pub binding: Ident,
    pub iterable: Expr,
    pub body: Block,
}

/// An expression.
#[derive(Clone, Debug, PartialEq)]
pub enum Expr {
    Ident(Ident),
    IntLiteral {
        span: Span,
        /// The literal as written, e.g. `1_000` or `0xFF`.
        value: String,
    },
    FloatLiteral {
        span: Span,
        value: String,
    },
    TextLiteral {
        span: Span,
        value: String,
    },
    CharLiteral {
        span: Span,
        value: String,
    },
    BoolLiteral {
        span: Span,
        value: bool,
    },
    NoneLiteral {
        span: Span,
    },
    /// The unit literal `()` — the value of type `Void`.
    Unit {
        span: Span,
    },
    Tuple {
        span: Span,
        elements: Vec<Expr>,
    },
    Paren {
        span: Span,
        inner: Box<Expr>,
    },
    Array {
        span: Span,
        elements: Vec<Expr>,
    },
    FnLiteral(FnLiteral),
    /// A `when` expression (D31): `otherwise` is mandatory.
    When(WhenExpr),
    /// `shared T(…)` / `managed T(…)` (D33).
    Allocation {
        span: Span,
        tier: AllocationTier,
        target: Box<Expr>,
    },
    Unary {
        span: Span,
        op: UnaryOp,
        operand: Box<Expr>,
    },
    Binary {
        span: Span,
        op: BinaryOp,
        left: Box<Expr>,
        right: Box<Expr>,
    },
    /// `&e` / `&mut e` (D36).
    Borrow {
        span: Span,
        mutable: bool,
        operand: Box<Expr>,
    },
    /// `expr as Type` — an explicit, checked conversion (D27).
    Cast {
        span: Span,
        expr: Box<Expr>,
        ty: TypeExpr,
    },
    Call {
        span: Span,
        callee: Box<Expr>,
        args: Vec<Argument>,
    },
    Index {
        span: Span,
        base: Box<Expr>,
        indices: Vec<Expr>,
    },
    Member {
        span: Span,
        base: Box<Expr>,
        name: MemberName,
    },
    /// The `?` propagation operator.
    Propagate {
        span: Span,
        expr: Box<Expr>,
    },
}

/// An anonymous function literal.
#[derive(Clone, Debug, PartialEq)]
pub struct FnLiteral {
    pub span: Span,
    pub params: Vec<Param>,
    pub return_type: Option<TypeExpr>,
    pub effects: Option<EffectList>,
    pub body: Block,
}

/// A `when` expression.
#[derive(Clone, Debug, PartialEq)]
pub struct WhenExpr {
    pub span: Span,
    pub branches: Vec<WhenExprBranch>,
}

/// One branch of a `when` expression.
#[derive(Clone, Debug, PartialEq)]
pub struct WhenExprBranch {
    pub span: Span,
    pub condition: Option<Expr>,
    pub value: Expr,
}

impl Expr {
    /// The span of the expression.
    pub fn span(&self) -> Span {
        match self {
            Expr::Ident(ident) => ident.span,
            Expr::IntLiteral { span, .. }
            | Expr::FloatLiteral { span, .. }
            | Expr::TextLiteral { span, .. }
            | Expr::CharLiteral { span, .. }
            | Expr::BoolLiteral { span, .. }
            | Expr::NoneLiteral { span }
            | Expr::Unit { span }
            | Expr::Tuple { span, .. }
            | Expr::Paren { span, .. }
            | Expr::Array { span, .. }
            | Expr::Allocation { span, .. }
            | Expr::Unary { span, .. }
            | Expr::Binary { span, .. }
            | Expr::Borrow { span, .. }
            | Expr::Cast { span, .. }
            | Expr::Call { span, .. }
            | Expr::Index { span, .. }
            | Expr::Member { span, .. }
            | Expr::Propagate { span, .. } => *span,
            Expr::FnLiteral(literal) => literal.span,
            Expr::When(when) => when.span,
        }
    }
}

/// The allocation tier chosen at the allocation site (D33).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AllocationTier {
    /// `shared` — reference-counted.
    Shared,
    /// `managed` — tracing garbage collected.
    Managed,
}

/// A unary operator.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UnaryOp {
    Neg,
    Not,
}

impl UnaryOp {
    pub fn as_str(self) -> &'static str {
        match self {
            UnaryOp::Neg => "-",
            UnaryOp::Not => "not",
        }
    }
}

/// A binary operator.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BinaryOp {
    Or,
    And,
    Eq,
    NotEq,
    Lt,
    LtEq,
    Gt,
    GtEq,
    In,
    Range,
    RangeInclusive,
    BitOr,
    BitXor,
    BitAnd,
    Shl,
    Shr,
    Add,
    Sub,
    Mul,
    Div,
    Rem,
}

impl BinaryOp {
    pub fn as_str(self) -> &'static str {
        match self {
            BinaryOp::Or => "or",
            BinaryOp::And => "and",
            BinaryOp::Eq => "==",
            BinaryOp::NotEq => "!=",
            BinaryOp::Lt => "<",
            BinaryOp::LtEq => "<=",
            BinaryOp::Gt => ">",
            BinaryOp::GtEq => ">=",
            BinaryOp::In => "in",
            BinaryOp::Range => "..",
            BinaryOp::RangeInclusive => "..=",
            BinaryOp::BitOr => "|",
            BinaryOp::BitXor => "^",
            BinaryOp::BitAnd => "&",
            BinaryOp::Shl => "<<",
            BinaryOp::Shr => ">>",
            BinaryOp::Add => "+",
            BinaryOp::Sub => "-",
            BinaryOp::Mul => "*",
            BinaryOp::Div => "/",
            BinaryOp::Rem => "%",
        }
    }
}

/// A member name: a field name or a tuple position.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MemberName {
    Ident(Ident),
    TupleIndex(u64),
}

/// A call argument, optionally labeled (`name: value`).
#[derive(Clone, Debug, PartialEq)]
pub struct Argument {
    pub span: Span,
    pub label: Option<Ident>,
    pub value: Expr,
}

/// A literal value.
#[derive(Clone, Debug, PartialEq)]
pub enum Literal {
    Int {
        span: Span,
        value: String,
    },
    Float {
        span: Span,
        value: String,
    },
    Text {
        span: Span,
        value: String,
    },
    Char {
        span: Span,
        value: String,
    },
    Bool {
        span: Span,
        value: bool,
    },
    None {
        span: Span,
    },
}

impl Literal {
    pub fn span(&self) -> Span {
        match self {
            Literal::Int { span, .. }
            | Literal::Float { span, .. }
            | Literal::Text { span, .. }
            | Literal::Char { span, .. }
            | Literal::Bool { span, .. }
            | Literal::None { span } => *span,
        }
    }

    /// The expression form of this literal.
    ///
    /// The grammar has both a `literal` production (used where a literal is
    /// required, e.g. a capability parameter) and a `primary_expr` alternative
    /// that includes literals; this conversion is what connects the two.
    pub fn into_expr(self) -> Expr {
        match self {
            Literal::Int { span, value } => Expr::IntLiteral { span, value },
            Literal::Float { span, value } => Expr::FloatLiteral { span, value },
            Literal::Text { span, value } => Expr::TextLiteral { span, value },
            Literal::Char { span, value } => Expr::CharLiteral { span, value },
            Literal::Bool { span, value } => Expr::BoolLiteral { span, value },
            Literal::None { span } => Expr::NoneLiteral { span },
        }
    }
}

/// A type expression.
#[derive(Clone, Debug, PartialEq)]
pub enum TypeExpr {
    /// `Name`, `a.b.Name`, `Box[T]`.
    Named {
        span: Span,
        path: Vec<Ident>,
        args: Vec<TypeExpr>,
    },
    /// `(A, B)`.
    Tuple {
        span: Span,
        elements: Vec<TypeExpr>,
    },
    /// `fn(A, B) -> C`.
    Fn {
        span: Span,
        params: Vec<TypeExpr>,
        return_type: Option<Box<TypeExpr>>,
    },
    /// `(A)`.
    Paren {
        span: Span,
        inner: Box<TypeExpr>,
    },
}

impl TypeExpr {
    pub fn span(&self) -> Span {
        match self {
            TypeExpr::Named { span, .. }
            | TypeExpr::Tuple { span, .. }
            | TypeExpr::Fn { span, .. }
            | TypeExpr::Paren { span, .. } => *span,
        }
    }
}
