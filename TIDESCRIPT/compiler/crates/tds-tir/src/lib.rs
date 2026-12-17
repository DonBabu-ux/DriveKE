//! `tds-tir` — TideScript typed intermediate representation (M3, Batch 3A).
//!
//! TIR sits between semantic analysis and any future lowering/code generation
//! stage. It is **not** the parser AST and it is **not** executable code.
//!
//! Design goals for this batch:
//! - independent of parser-specific AST structures (`tds-ast` is not a dependency);
//! - every node carries the type and source span information needed by later stages;
//! - values are identified by stable, unit-local IDs rather than by source names;
//! - the shape is conservative: it represents only constructs the current compiler
//!   already understands, and uses explicit `Opaque`/`Unknown` forms for deferred
//!   features instead of guessing semantics.
//!
//! This batch does not implement lowering, bytecode, verification, a VM, or
//! execution. A `TirUnit` is data; it cannot run.

pub mod validate;

use std::fmt;
use tds_lexer::Span;

/// TIR format version. Bump only when the representation changes incompatibly.
pub const TIR_VERSION: u32 = 1;

/// A stable, unit-local function identifier.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct FunctionId(pub u32);

/// A stable, unit-local value identifier (parameter, local, constant, global).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ValueId(pub u32);

/// A stable, unit-local type declaration identifier.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct TypeId(pub u32);

/// A stable, unit-local block identifier.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct BlockId(pub u32);

/// A compilation unit lowered to TIR.
#[derive(Clone, Debug, PartialEq)]
pub struct TirUnit {
    /// The unit name, e.g. `app.main`.
    pub name: String,
    pub span: Span,
    /// Format version for this unit.
    pub version: u32,
    /// Imported unit paths, preserved for later cross-unit work.
    pub imports: Vec<Import>,
    /// Named type declarations (records, enums, aliases) present in the unit.
    pub types: Vec<TypeDecl>,
    /// Unit-level value declarations (const/var).
    pub globals: Vec<GlobalDecl>,
    /// Functions, including foreign declarations represented as signatures/bodies.
    pub functions: Vec<Function>,
}

impl TirUnit {
    pub fn new(name: impl Into<String>, span: Span) -> Self {
        Self {
            name: name.into(),
            span,
            version: TIR_VERSION,
            imports: Vec::new(),
            types: Vec::new(),
            globals: Vec::new(),
            functions: Vec::new(),
        }
    }

    /// Structurally validate the unit.
    pub fn validate(&self) -> Result<(), ValidationError> {
        validate::validate_unit(self)
    }
}

/// An imported unit.
#[derive(Clone, Debug, PartialEq)]
pub struct Import {
    pub path: String,
    pub alias: Option<String>,
    pub span: Span,
}

/// Visibility preserved from the source declaration.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Visibility {
    Private,
    Open,
}

/// A named type declaration.
#[derive(Clone, Debug, PartialEq)]
pub struct TypeDecl {
    pub id: TypeId,
    pub name: String,
    pub visibility: Visibility,
    pub type_params: Vec<String>,
    pub kind: TypeDeclKind,
    pub span: Span,
}

/// The body of a named type declaration.
#[derive(Clone, Debug, PartialEq)]
pub enum TypeDeclKind {
    Record(RecordType),
    Enum(EnumType),
    Alias(TirType),
    /// A declaration whose structure is known but not fully modelled by Batch 3A.
    Opaque,
}

/// A record type.
#[derive(Clone, Debug, PartialEq)]
pub struct RecordType {
    pub fields: Vec<Field>,
}

/// A record field.
#[derive(Clone, Debug, PartialEq)]
pub struct Field {
    pub name: String,
    pub mutable: bool,
    pub ty: TirType,
    pub has_default: bool,
    pub span: Span,
}

/// An enum type.
#[derive(Clone, Debug, PartialEq)]
pub struct EnumType {
    pub variants: Vec<Variant>,
}

/// An enum variant.
#[derive(Clone, Debug, PartialEq)]
pub struct Variant {
    pub name: String,
    pub payload: Vec<Field>,
    pub span: Span,
}

/// A unit-level const/var declaration.
#[derive(Clone, Debug, PartialEq)]
pub struct GlobalDecl {
    pub id: ValueId,
    pub name: String,
    pub visibility: Visibility,
    pub mutable: bool,
    pub ty: TirType,
    /// Initializer, when present and representable.
    pub init: Option<Expr>,
    pub span: Span,
}

/// A function or foreign function declaration.
#[derive(Clone, Debug, PartialEq)]
pub struct Function {
    pub id: FunctionId,
    pub name: String,
    pub visibility: Visibility,
    /// A free-form kind label, e.g. "function" or "foreign".
    pub kind: FunctionKind,
    pub type_params: Vec<String>,
    pub params: Vec<Param>,
    pub return_type: TirType,
    pub locals: Vec<Local>,
    pub body: Option<Block>,
    pub span: Span,
}

/// Function kind.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FunctionKind {
    Function,
    Foreign,
}

/// A function parameter.
#[derive(Clone, Debug, PartialEq)]
pub struct Param {
    pub id: ValueId,
    pub name: String,
    pub ty: TirType,
    pub span: Span,
}

/// A local variable declaration.
#[derive(Clone, Debug, PartialEq)]
pub struct Local {
    pub id: ValueId,
    pub name: String,
    pub mutable: bool,
    pub ty: TirType,
    pub span: Span,
}

/// A block of statements.
#[derive(Clone, Debug, PartialEq)]
pub struct Block {
    pub id: BlockId,
    pub stmts: Vec<Stmt>,
    pub span: Span,
}

/// A statement.
#[derive(Clone, Debug, PartialEq)]
pub enum Stmt {
    Let {
        local: ValueId,
        value: Expr,
        span: Span,
    },
    Assign {
        target: Place,
        value: Expr,
        span: Span,
    },
    Expr {
        expr: Expr,
        span: Span,
    },
    Return {
        value: Option<Expr>,
        span: Span,
    },
    If {
        cond: Expr,
        then_block: Block,
        else_block: Option<Block>,
        span: Span,
    },
    While {
        cond: Expr,
        body: Block,
        span: Span,
    },
    Loop {
        body: Block,
        span: Span,
    },
    For {
        binding: ValueId,
        binding_name: String,
        binding_ty: TirType,
        iterable: Expr,
        body: Block,
        span: Span,
    },
    Break {
        span: Span,
    },
    Continue {
        span: Span,
    },
    Block {
        block: Block,
        span: Span,
    },
    /// A statement that exists in source but is deferred from full TIR semantics.
    Opaque {
        kind: String,
        span: Span,
    },
}

/// A writable place.
#[derive(Clone, Debug, PartialEq)]
pub enum Place {
    Local { id: ValueId, span: Span },
    Global { id: ValueId, span: Span },
    Field { base: Box<Expr>, name: String, span: Span },
    Index { base: Box<Expr>, index: Box<Expr>, span: Span },
    Deref { base: Box<Expr>, span: Span },
}

impl Place {
    pub fn span(&self) -> Span {
        match self {
            Place::Local { span, .. }
            | Place::Global { span, .. }
            | Place::Field { span, .. }
            | Place::Index { span, .. }
            | Place::Deref { span, .. } => *span,
        }
    }
}

/// A typed expression.
#[derive(Clone, Debug, PartialEq)]
pub struct Expr {
    pub kind: ExprKind,
    pub ty: TirType,
    pub span: Span,
}

impl Expr {
    pub fn new(kind: ExprKind, ty: TirType, span: Span) -> Self {
        Self { kind, ty, span }
    }
}

/// Expression forms.
#[derive(Clone, Debug, PartialEq)]
pub enum ExprKind {
    IntLiteral(String),
    FloatLiteral(String),
    BoolLiteral(bool),
    TextLiteral(String),
    CharLiteral(String),
    NoneLiteral,
    UnitLiteral,
    Local(ValueId),
    Global(ValueId),
    Function(FunctionId),
    Unary {
        op: UnaryOp,
        expr: Box<Expr>,
    },
    Binary {
        op: BinaryOp,
        left: Box<Expr>,
        right: Box<Expr>,
    },
    Cast {
        expr: Box<Expr>,
        target: TirType,
    },
    Call {
        callee: Box<Expr>,
        args: Vec<Expr>,
    },
    Field {
        base: Box<Expr>,
        name: String,
    },
    Index {
        base: Box<Expr>,
        index: Box<Expr>,
    },
    Tuple {
        items: Vec<Expr>,
    },
    Array {
        items: Vec<Expr>,
    },
    Range {
        start: Box<Expr>,
        end: Box<Expr>,
        inclusive: bool,
    },
    If {
        cond: Box<Expr>,
        then_value: Box<Expr>,
        else_value: Box<Expr>,
    },
    Block {
        block: Box<BlockExpr>,
    },
    /// A source construct that is semantically real but not yet lowered precisely.
    Opaque {
        kind: String,
    },
}

/// A block expression (last value optional for now).
#[derive(Clone, Debug, PartialEq)]
pub struct BlockExpr {
    pub stmts: Vec<Stmt>,
    pub tail: Option<Box<Expr>>,
    pub span: Span,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UnaryOp {
    Neg,
    Not,
    BitNot,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BinaryOp {
    Add,
    Sub,
    Mul,
    Div,
    Rem,
    Eq,
    NotEq,
    Lt,
    LtEq,
    Gt,
    GtEq,
    And,
    Or,
    BitAnd,
    BitOr,
    BitXor,
    Shl,
    Shr,
}

/// A type as represented in TIR.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum TirType {
    Unit,
    Bool,
    Int(IntWidth),
    UInt(IntWidth),
    Float(FloatWidth),
    Text,
    Char,
    Array(Box<TirType>),
    Tuple(Vec<TirType>),
    Record(TypeId),
    Enum(TypeId),
    Function {
        params: Vec<TirType>,
        ret: Box<TirType>,
    },
    Named {
        name: String,
        args: Vec<TirType>,
    },
    GenericParam(String),
    Ref {
        mutable: bool,
        inner: Box<TirType>,
    },
    /// A type that exists in the language surface but is deferred in this batch.
    Opaque(String),
    /// A type that could not be resolved; preserved for graceful degradation.
    Unknown,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum IntWidth {
    I8,
    I16,
    I32,
    I64,
    ISize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum FloatWidth {
    F32,
    F64,
}

impl TirType {
    pub fn is_unknown(&self) -> bool {
        matches!(self, TirType::Unknown)
    }
}

impl fmt::Display for TirType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            TirType::Unit => write!(f, "Unit"),
            TirType::Bool => write!(f, "Bool"),
            TirType::Int(w) => write!(f, "{w:?}"),
            TirType::UInt(w) => write!(f, "U{w:?}"),
            TirType::Float(w) => write!(f, "{w:?}"),
            TirType::Text => write!(f, "Text"),
            TirType::Char => write!(f, "Char"),
            TirType::Array(inner) => write!(f, "Array[{inner}]"),
            TirType::Tuple(items) => {
                write!(f, "(")?;
                for (i, it) in items.iter().enumerate() {
                    if i > 0 { write!(f, ", ")?; }
                    write!(f, "{it}")?;
                }
                write!(f, ")")
            }
            TirType::Record(id) => write!(f, "Record#{}", id.0),
            TirType::Enum(id) => write!(f, "Enum#{}", id.0),
            TirType::Function { params, ret } => {
                write!(f, "fn(")?;
                for (i, p) in params.iter().enumerate() {
                    if i > 0 { write!(f, ", ")?; }
                    write!(f, "{p}")?;
                }
                write!(f, ") -> {ret}")
            }
            TirType::Named { name, args } => {
                write!(f, "{name}")?;
                if !args.is_empty() {
                    write!(f, "[")?;
                    for (i, a) in args.iter().enumerate() {
                        if i > 0 { write!(f, ", ")?; }
                        write!(f, "{a}")?;
                    }
                    write!(f, "]")?;
                }
                Ok(())
            }
            TirType::GenericParam(name) => write!(f, "{name}"),
            TirType::Ref { mutable, inner } => {
                if *mutable { write!(f, "&mut {inner}") } else { write!(f, "&{inner}") }
            }
            TirType::Opaque(name) => write!(f, "Opaque({name})"),
            TirType::Unknown => write!(f, "Unknown"),
        }
    }
}

impl fmt::Display for IntWidth {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            IntWidth::I8 => "I8",
            IntWidth::I16 => "I16",
            IntWidth::I32 => "I32",
            IntWidth::I64 => "I64",
            IntWidth::ISize => "ISize",
        };
        write!(f, "{s}")
    }
}

impl fmt::Display for FloatWidth {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self { FloatWidth::F32 => "F32", FloatWidth::F64 => "F64" };
        write!(f, "{s}")
    }
}

/// A structural validation error.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ValidationError {
    pub kind: ValidationErrorKind,
    pub message: String,
    pub span: Option<Span>,
}

impl ValidationError {
    pub fn new(kind: ValidationErrorKind, message: impl Into<String>, span: Option<Span>) -> Self {
        Self { kind, message: message.into(), span }
    }
}

impl fmt::Display for ValidationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if let Some(span) = self.span {
            write!(
                f,
                "{:?} at {}:{}: {}",
                self.kind, span.start.line, span.start.col, self.message
            )
        } else {
            write!(f, "{:?}: {}", self.kind, self.message)
        }
    }
}

impl std::error::Error for ValidationError {}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ValidationErrorKind {
    DuplicateFunctionId,
    DuplicateValueId,
    DuplicateTypeId,
    DuplicateBlockId,
    UnknownValueId,
    UnknownFunctionId,
    UnknownTypeId,
    UnknownBlockId,
    InvalidTypeReference,
    MissingType,
    MalformedStructure,
}
