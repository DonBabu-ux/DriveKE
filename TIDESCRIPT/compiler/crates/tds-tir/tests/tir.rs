use std::collections::HashSet;

use tds_lexer::Span;
use tds_tir::{
    Block, BlockExpr, BinaryOp, Expr, ExprKind, Field, Function, FunctionId, FunctionKind,
    GlobalDecl, Local, Param, Place, RecordType, Stmt, TirType, TirUnit, TypeDecl, TypeDeclKind,
    TypeId, ValidationErrorKind, ValueId, Visibility,
};

fn span(line: u32) -> Span {
    Span {
        start: tds_lexer::Location::new(line, 1, 0),
        end: tds_lexer::Location::new(line, 1, 0),
    }
}

#[test]
fn empty_unit_is_valid() {
    let unit = TirUnit::new("app.empty", span(1));
    assert!(unit.validate().is_ok());
}

#[test]
fn duplicate_type_ids_are_rejected() {
    let mut unit = TirUnit::new("app.dups", span(1));
    unit.types.push(TypeDecl {
        id: TypeId(0),
        name: "A".into(),
        visibility: Visibility::Private,
        type_params: Vec::new(),
        kind: TypeDeclKind::Opaque,
        span: span(1),
    });
    unit.types.push(TypeDecl {
        id: TypeId(0),
        name: "B".into(),
        visibility: Visibility::Private,
        type_params: Vec::new(),
        kind: TypeDeclKind::Opaque,
        span: span(2),
    });
    let err = unit.validate().unwrap_err();
    assert_eq!(err.kind, ValidationErrorKind::DuplicateTypeId);
    assert_eq!(err.span.unwrap().start.line, 2);
}

#[test]
fn duplicate_function_ids_are_rejected() {
    let mut unit = TirUnit::new("app.dups", span(1));
    unit.functions.push(Function {
        id: FunctionId(0),
        name: "a".into(),
        visibility: Visibility::Private,
        kind: FunctionKind::Function,
        type_params: Vec::new(),
        params: Vec::new(),
        return_type: TirType::Unit,
        locals: Vec::new(),
        body: Some(Block { id: tds_tir::BlockId(0), stmts: Vec::new(), span: span(1) }),
        span: span(1),
    });
    unit.functions.push(Function {
        id: FunctionId(0),
        name: "b".into(),
        visibility: Visibility::Private,
        kind: FunctionKind::Function,
        type_params: Vec::new(),
        params: Vec::new(),
        return_type: TirType::Unit,
        locals: Vec::new(),
        body: Some(Block { id: tds_tir::BlockId(1), stmts: Vec::new(), span: span(2) }),
        span: span(2),
    });
    let err = unit.validate().unwrap_err();
    assert_eq!(err.kind, ValidationErrorKind::DuplicateFunctionId);
}

#[test]
fn foreign_function_must_not_have_body() {
    let mut unit = TirUnit::new("app.foreign", span(1));
    unit.functions.push(Function {
        id: FunctionId(0),
        name: "cputs".into(),
        visibility: Visibility::Private,
        kind: FunctionKind::Foreign,
        type_params: Vec::new(),
        params: Vec::new(),
        return_type: TirType::Unit,
        locals: Vec::new(),
        body: Some(Block { id: tds_tir::BlockId(0), stmts: Vec::new(), span: span(1) }),
        span: span(1),
    });
    let err = unit.validate().unwrap_err();
    assert_eq!(err.kind, ValidationErrorKind::MalformedStructure);
}

#[test]
fn plain_function_requires_body() {
    let mut unit = TirUnit::new("app.body", span(1));
    unit.functions.push(Function {
        id: FunctionId(0),
        name: "a".into(),
        visibility: Visibility::Private,
        kind: FunctionKind::Function,
        type_params: Vec::new(),
        params: Vec::new(),
        return_type: TirType::Unit,
        locals: Vec::new(),
        body: None,
        span: span(1),
    });
    let err = unit.validate().unwrap_err();
    assert_eq!(err.kind, ValidationErrorKind::MalformedStructure);
}

#[test]
fn unknown_value_id_is_rejected() {
    let mut unit = TirUnit::new("app.value", span(1));
    unit.functions.push(Function {
        id: FunctionId(0),
        name: "a".into(),
        visibility: Visibility::Private,
        kind: FunctionKind::Function,
        type_params: Vec::new(),
        params: Vec::new(),
        return_type: TirType::Unit,
        locals: Vec::new(),
        body: Some(Block {
            id: tds_tir::BlockId(0),
            stmts: vec![Stmt::Expr {
                expr: Expr::new(ExprKind::Local(ValueId(9)), TirType::Unit, span(2)),
                span: span(2),
            }],
            span: span(1),
        }),
        span: span(1),
    });
    let err = unit.validate().unwrap_err();
    assert_eq!(err.kind, ValidationErrorKind::UnknownValueId);
    assert_eq!(err.span.unwrap().start.line, 2);
}

#[test]
fn unknown_function_id_is_rejected() {
    let mut unit = TirUnit::new("app.func", span(1));
    unit.functions.push(Function {
        id: FunctionId(0),
        name: "a".into(),
        visibility: Visibility::Private,
        kind: FunctionKind::Function,
        type_params: Vec::new(),
        params: Vec::new(),
        return_type: TirType::Unit,
        locals: Vec::new(),
        body: Some(Block {
            id: tds_tir::BlockId(0),
            stmts: vec![Stmt::Expr {
                expr: Expr::new(ExprKind::Function(FunctionId(9)), TirType::Unit, span(3)),
                span: span(3),
            }],
            span: span(1),
        }),
        span: span(1),
    });
    let err = unit.validate().unwrap_err();
    assert_eq!(err.kind, ValidationErrorKind::UnknownFunctionId);
}

#[test]
fn unknown_type_id_is_rejected() {
    let mut unit = TirUnit::new("app.type", span(1));
    unit.functions.push(Function {
        id: FunctionId(0),
        name: "a".into(),
        visibility: Visibility::Private,
        kind: FunctionKind::Function,
        type_params: Vec::new(),
        params: Vec::new(),
        return_type: TirType::Record(TypeId(42)),
        locals: Vec::new(),
        body: Some(Block { id: tds_tir::BlockId(0), stmts: Vec::new(), span: span(1) }),
        span: span(1),
    });
    let err = unit.validate().unwrap_err();
    assert_eq!(err.kind, ValidationErrorKind::UnknownTypeId);
}

#[test]
fn duplicate_block_ids_are_rejected() {
    let mut unit = TirUnit::new("app.blocks", span(1));
    let body = Block {
        id: tds_tir::BlockId(7),
        stmts: vec![Stmt::Block {
            block: Block { id: tds_tir::BlockId(7), stmts: Vec::new(), span: span(4) },
            span: span(4),
        }],
        span: span(1),
    };
    unit.functions.push(Function {
        id: FunctionId(0),
        name: "a".into(),
        visibility: Visibility::Private,
        kind: FunctionKind::Function,
        type_params: Vec::new(),
        params: Vec::new(),
        return_type: TirType::Unit,
        locals: Vec::new(),
        body: Some(body),
        span: span(1),
    });
    let err = unit.validate().unwrap_err();
    assert_eq!(err.kind, ValidationErrorKind::DuplicateBlockId);
}

#[test]
fn shadowed_locals_are_distinguishable_by_id() {
    let outer = Local {
        id: ValueId(0),
        name: "a".into(),
        mutable: true,
        ty: TirType::Int(tds_tir::IntWidth::I32),
        span: span(1),
    };
    let inner = Local {
        id: ValueId(1),
        name: "a".into(),
        mutable: true,
        ty: TirType::Text,
        span: span(2),
    };
    assert_ne!(outer.id, inner.id);
    assert_ne!(outer, inner);
}

#[test]
fn function_locals_and_params_share_scope() {
    let mut unit = TirUnit::new("app.scopes", span(1));
    let params = vec![Param {
        id: ValueId(0),
        name: "x".into(),
        ty: TirType::Int(tds_tir::IntWidth::I32),
        span: span(2),
    }];
    let locals = vec![Local {
        id: ValueId(0),
        name: "y".into(),
        mutable: true,
        ty: TirType::Int(tds_tir::IntWidth::I32),
        span: span(3),
    }];
    unit.functions.push(Function {
        id: FunctionId(0),
        name: "a".into(),
        visibility: Visibility::Private,
        kind: FunctionKind::Function,
        type_params: Vec::new(),
        params,
        return_type: TirType::Unit,
        locals,
        body: Some(Block { id: tds_tir::BlockId(0), stmts: Vec::new(), span: span(4) }),
        span: span(1),
    });
    let err = unit.validate().unwrap_err();
    assert_eq!(err.kind, ValidationErrorKind::DuplicateValueId);
}

#[test]
fn global_ids_cannot_collide_with_params() {
    let mut unit = TirUnit::new("app.globals", span(1));
    unit.globals.push(GlobalDecl {
        id: ValueId(0),
        name: "g".into(),
        visibility: Visibility::Private,
        mutable: false,
        ty: TirType::Int(tds_tir::IntWidth::I32),
        init: None,
        span: span(1),
    });
    unit.functions.push(Function {
        id: FunctionId(0),
        name: "a".into(),
        visibility: Visibility::Private,
        kind: FunctionKind::Function,
        type_params: Vec::new(),
        params: vec![Param {
            id: ValueId(0),
            name: "x".into(),
            ty: TirType::Int(tds_tir::IntWidth::I32),
            span: span(2),
        }],
        return_type: TirType::Unit,
        locals: Vec::new(),
        body: Some(Block { id: tds_tir::BlockId(0), stmts: Vec::new(), span: span(3) }),
        span: span(1),
    });
    let err = unit.validate().unwrap_err();
    assert_eq!(err.kind, ValidationErrorKind::DuplicateValueId);
}

#[test]
fn record_types_and_composite_types_are_representable() {
    let mut unit = TirUnit::new("app.types", span(1));
    unit.types.push(TypeDecl {
        id: TypeId(0),
        name: "Point".into(),
        visibility: Visibility::Open,
        type_params: Vec::new(),
        kind: TypeDeclKind::Record(RecordType {
            fields: vec![
                Field {
                    name: "x".into(),
                    mutable: false,
                    ty: TirType::Int(tds_tir::IntWidth::I32),
                    has_default: false,
                    span: span(2),
                },
                Field {
                    name: "y".into(),
                    mutable: true,
                    ty: TirType::Int(tds_tir::IntWidth::I32),
                    has_default: false,
                    span: span(3),
                },
            ],
        }),
        span: span(1),
    });

    let tuple_ty = TirType::Tuple(vec![
        TirType::Int(tds_tir::IntWidth::I8),
        TirType::Bool,
    ]);
    let fn_ty = TirType::Function {
        params: vec![TirType::Text],
        ret: Box::new(TirType::Unit),
    };
    let arr_ty = TirType::Array(Box::new(TirType::Record(TypeId(0))));
    assert!(tuple_ty != fn_ty);
    assert!(arr_ty != TirType::Array(Box::new(TirType::Record(TypeId(1)))));
    assert!(unit.validate().is_ok());
}

#[test]
fn statements_and_control_flow_are_representable() {
    let mut unit = TirUnit::new("app.control", span(1));
    let cond = Expr::new(ExprKind::BoolLiteral(true), TirType::Bool, span(2));
    let body = Block { id: tds_tir::BlockId(1), stmts: Vec::new(), span: span(2) };
    let else_body = Block { id: tds_tir::BlockId(2), stmts: Vec::new(), span: span(3) };
    unit.functions.push(Function {
        id: FunctionId(0),
        name: "a".into(),
        visibility: Visibility::Private,
        kind: FunctionKind::Function,
        type_params: Vec::new(),
        params: Vec::new(),
        return_type: TirType::Unit,
        locals: Vec::new(),
        body: Some(Block {
            id: tds_tir::BlockId(0),
            stmts: vec![
                Stmt::If {
                    cond,
                    then_block: body,
                    else_block: Some(else_body),
                    span: span(2),
                },
                Stmt::While {
                    cond: Expr::new(ExprKind::BoolLiteral(false), TirType::Bool, span(4)),
                    body: Block { id: tds_tir::BlockId(3), stmts: Vec::new(), span: span(4) },
                    span: span(4),
                },
                Stmt::Loop {
                    body: Block {
                        id: tds_tir::BlockId(4),
                        stmts: vec![
                            Stmt::Break { span: span(5) },
                            Stmt::Continue { span: span(6) },
                        ],
                        span: span(4),
                    },
                    span: span(4),
                },
            ],
            span: span(1),
        }),
        span: span(1),
    });
    assert!(unit.validate().is_ok());
}

#[test]
fn spans_are_preserved() {
    let expr = Expr::new(ExprKind::TextLiteral("hi".into()), TirType::Text, span(7));
    let place = Place::Local { id: ValueId(0), span: span(8) };
    let block = BlockExpr { stmts: Vec::new(), tail: None, span: span(9) };
    assert_eq!(expr.span.start.line, 7);
    assert_eq!(place.span().start.line, 8);
    assert_eq!(block.span.start.line, 9);
}

#[test]
fn unknown_and_opaque_types_are_preserved_not_dropped() {
    let ty = TirType::Unknown;
    let opaque = TirType::Opaque("Capability[File]".into());
    assert!(ty.is_unknown());
    assert!(!opaque.is_unknown());
    assert_eq!(ty.to_string(), "Unknown");
    assert_eq!(opaque.to_string(), "Opaque(Capability[File])");
}

#[test]
fn display_renders_types_stably() {
    assert_eq!(TirType::Unit.to_string(), "Unit");
    assert_eq!(TirType::Bool.to_string(), "Bool");
    assert_eq!(TirType::Int(tds_tir::IntWidth::I8).to_string(), "I8");
    assert_eq!(TirType::UInt(tds_tir::IntWidth::I32).to_string(), "UI32");
    assert_eq!(TirType::Float(tds_tir::FloatWidth::F64).to_string(), "F64");
    assert_eq!(TirType::Text.to_string(), "Text");
    assert_eq!(TirType::Char.to_string(), "Char");
    assert_eq!(
        TirType::Array(Box::new(TirType::Bool)).to_string(),
        "Array[Bool]"
    );
    assert_eq!(
        TirType::Tuple(vec![TirType::Bool, TirType::Text]).to_string(),
        "(Bool, Text)"
    );
    assert_eq!(
        TirType::Function { params: vec![TirType::Text], ret: Box::new(TirType::Unit) }.to_string(),
        "fn(Text) -> Unit"
    );
    assert_eq!(
        TirType::Named { name: "Option".into(), args: vec![TirType::Text] }.to_string(),
        "Option[Text]"
    );
    assert_eq!(TirType::GenericParam("T".into()).to_string(), "T");
    assert_eq!(
        TirType::Ref { mutable: true, inner: Box::new(TirType::Bool) }.to_string(),
        "&mut Bool"
    );
    assert_eq!(
        TirType::Ref { mutable: false, inner: Box::new(TirType::Bool) }.to_string(),
        "&Bool"
    );
    assert_eq!(TirType::Record(TypeId(3)).to_string(), "Record#3");
    assert_eq!(TirType::Enum(TypeId(4)).to_string(), "Enum#4");
}

#[test]
fn malformed_units_are_rejected() {
    let unit = TirUnit::new("   ", span(1));
    let err = unit.validate().unwrap_err();
    assert_eq!(err.kind, ValidationErrorKind::MalformedStructure);
}

#[test]
fn structural_validation_covers_places() {
    let mut unit = TirUnit::new("app.places", span(1));
    unit.functions.push(Function {
        id: FunctionId(0),
        name: "a".into(),
        visibility: Visibility::Private,
        kind: FunctionKind::Function,
        type_params: Vec::new(),
        params: Vec::new(),
        return_type: TirType::Unit,
        locals: Vec::new(),
        body: Some(Block {
            id: tds_tir::BlockId(0),
            stmts: vec![Stmt::Assign {
                target: Place::Local { id: ValueId(3), span: span(2) },
                value: Expr::new(ExprKind::BoolLiteral(true), TirType::Bool, span(2)),
                span: span(2),
            }],
            span: span(1),
        }),
        span: span(1),
    });
    let err = unit.validate().unwrap_err();
    assert_eq!(err.kind, ValidationErrorKind::UnknownValueId);
}

#[test]
fn valid_function_with_globals_is_ok() {
    let mut unit = TirUnit::new("app.ok", span(1));
    unit.globals.push(GlobalDecl {
        id: ValueId(0),
        name: "g".into(),
        visibility: Visibility::Open,
        mutable: false,
        ty: TirType::Int(tds_tir::IntWidth::I32),
        init: Some(Expr::new(ExprKind::IntLiteral("3".into()), TirType::Int(tds_tir::IntWidth::I32), span(1))),
        span: span(1),
    });
    unit.functions.push(Function {
        id: FunctionId(0),
        name: "a".into(),
        visibility: Visibility::Private,
        kind: FunctionKind::Function,
        type_params: Vec::new(),
        params: Vec::new(),
        return_type: TirType::Unit,
        locals: Vec::new(),
        body: Some(Block {
            id: tds_tir::BlockId(0),
            stmts: vec![Stmt::Expr {
                expr: Expr::new(ExprKind::Global(ValueId(0)), TirType::Int(tds_tir::IntWidth::I32), span(2)),
                span: span(2),
            }],
            span: span(1),
        }),
        span: span(1),
    });
    assert!(unit.validate().is_ok());
}

#[test]
fn ids_are_stable_within_a_unit() {
    let mut seen = HashSet::new();
    let ids = [FunctionId(0), FunctionId(1), FunctionId(2)];
    for id in ids { assert!(seen.insert(id)); }
}
