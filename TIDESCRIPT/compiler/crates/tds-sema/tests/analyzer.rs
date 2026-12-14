//! Batch 2A tests — the semantic core.
//!
//! These tests assert **exact diagnostic codes**. A test never accepts
//! "there was some error": the stable code and its meaning are part of the
//! approved contract (`specification/TYPE_SYSTEM.md` §10, D87).

use std::path::PathBuf;

use tds_lexer::lex;
use tds_parser::Parser;
use tds_sema::builtins::{find_builtin_unit, is_predeclared_name, predeclared_functions, predeclared_types};
use tds_sema::diagnostic::SemanticErrorCode;
use tds_sema::symbols::{ScopeKind, Symbol, SymbolTable, ValueSymbol};
use tds_sema::types::{compatible, float_literal_fits, integer_literal_fits, parse_float_literal, parse_int_literal, Primitive, Type};
use tds_sema::{AnalysisResult, Analyzer};
use tds_lexer::Location;

fn analyze(source: &str) -> AnalysisResult {
    let lexed = lex(source);
    assert!(
        lexed.diagnostics.is_empty(),
        "unexpected lexical errors in test source: {:?}",
        lexed.diagnostics
    );
    let parsed = Parser::new(lexed.tokens).parse_unit_file();
    assert!(
        parsed.diagnostics.is_empty(),
        "unexpected syntax errors in test source: {:?}",
        parsed.diagnostics
    );
    let unit = parsed
        .unit
        .expect("a parse with no diagnostics must produce a unit");
    Analyzer::new(&unit).run()
}

fn codes(result: &AnalysisResult) -> Vec<&'static str> {
    result
        .diagnostics
        .iter()
        .map(|diagnostic| diagnostic.code)
        .collect()
}

fn example(name: &str) -> String {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../../examples")
        .join(name);
    std::fs::read_to_string(&path).unwrap_or_else(|error| panic!("cannot read {}: {}", path.display(), error))
}

#[test]
fn diagnostic_catalog_is_stable() {
    let expected = [
        "TDS-T0001", "TDS-T0002", "TDS-T0003", "TDS-T0004", "TDS-T0005", "TDS-T0006",
        "TDS-T0007", "TDS-T0008", "TDS-T0009", "TDS-T0010", "TDS-T0011", "TDS-T0012",
        "TDS-T0013", "TDS-T0014", "TDS-T0015", "TDS-T0016", "TDS-T0017",
    ];
    let all = [
        SemanticErrorCode::UnknownType,
        SemanticErrorCode::TypeMismatch,
        SemanticErrorCode::CannotInfer,
        SemanticErrorCode::ImmutableAssignment,
        SemanticErrorCode::UnknownMember,
        SemanticErrorCode::MissingField,
        SemanticErrorCode::ArityMismatch,
        SemanticErrorCode::InvalidOperands,
        SemanticErrorCode::InvalidCondition,
        SemanticErrorCode::InvalidPropagation,
        SemanticErrorCode::LiteralOutOfRange,
        SemanticErrorCode::InvalidReturn,
        SemanticErrorCode::PredeclaredShadow,
        SemanticErrorCode::DuplicateDefinition,
        SemanticErrorCode::BranchTypeMismatch,
        SemanticErrorCode::NotVisible,
        SemanticErrorCode::UnknownIdentifier,
    ];
    let actual: Vec<_> = all.iter().map(|code| code.code()).collect();
    assert_eq!(actual, expected);
}

#[test]
fn compatibility_has_no_implicit_conversions_or_subtyping() {
    let int = Type::Primitive(Primitive::Int32);
    let wide = Type::Primitive(Primitive::Int64);
    let dynamic = Type::Primitive(Primitive::Dynamic);
    assert!(compatible(&int, &int));
    assert!(!compatible(&int, &wide));
    assert!(!compatible(&int, &dynamic));
    assert!(compatible(&Type::Unknown, &int));
    assert!(compatible(&int, &Type::Unknown));

    let a = Type::Named { unit: "app.t".into(), name: "A".into(), args: vec![] };
    let b = Type::Named { unit: "app.t".into(), name: "B".into(), args: vec![] };
    assert!(!compatible(&a, &b));
}

#[test]
fn literal_adaptation_checks_ranges() {
    assert_eq!(parse_int_literal("1_000"), Some(1000));
    assert_eq!(parse_int_literal("0xFF"), Some(255));
    assert_eq!(parse_int_literal("0b1010"), Some(10));
    assert_eq!(parse_int_literal("0o17"), Some(15));
    assert_eq!(parse_float_literal("3.5"), Some(3.5));
    assert!(integer_literal_fits(Primitive::Int8, -128));
    assert!(integer_literal_fits(Primitive::UInt8, 255));
    assert!(!integer_literal_fits(Primitive::Int8, 128));
    assert!(!integer_literal_fits(Primitive::UInt8, -1));
    assert!(float_literal_fits(Primitive::Float32, 3.5));
}

#[test]
fn scopes_allow_shadowing_but_reject_duplicates() {
    let mut table = SymbolTable::new();
    let span = dummy_span();
    let symbol = || Symbol::Value(ValueSymbol {
        ty: Type::Primitive(Primitive::Int32),
        mutable: false,
        constant: true,
        span,
        decl_order: 1,
    });
    assert!(table.declare("x", symbol()).is_none());
    assert!(table.declare("x", symbol()).is_some());
    table.push_scope(ScopeKind::Block);
    assert!(table.declare("x", symbol()).is_none());
    assert_eq!(table.lookup("x").unwrap().clone(), symbol());
    table.pop_scope();
    assert_eq!(table.depth(), 1);
}

#[test]
fn predeclared_registry_is_frozen() {
    assert!(is_predeclared_name("Int32"));
    assert!(is_predeclared_name("Option"));
    assert!(is_predeclared_name("RawPtr"));
    assert!(is_predeclared_name("some"));
    assert!(!is_predeclared_name("main"));
    assert_eq!(predeclared_types().len(), 24);
    let function_names: Vec<_> = predeclared_functions().iter().map(|f| f.name.clone()).collect();
    assert_eq!(
        function_names,
        ["some", "ok", "err", "request", "verify", "revoke", "reveal", "redact",
         "addr_of", "ptr_null", "ptr_read", "ptr_write", "ptr_offset", "ptr_is_null"]
    );
    let request = predeclared_functions().into_iter().find(|f| f.name == "request").unwrap();
    assert!(request.variadic);
    let console = find_builtin_unit("core.console").unwrap();
    assert_eq!(console.members.iter().map(|m| m.name.as_str()).collect::<Vec<_>>(), ["print", "println"]);
}

#[test]
fn valid_program_has_no_semantic_errors() {
    let result = analyze(&example("hello.tds"));
    assert!(result.is_ok(), "{:?}", result.diagnostics);
}

#[test]
fn unknown_identifier_has_exact_code() {
    let result = analyze("unit app.t; fn f() -> Void do missing(); end");
    assert_eq!(codes(&result), ["TDS-T0017"]);
}

#[test]
fn duplicate_and_predeclared_names_have_exact_codes() {
    let duplicate = analyze("unit app.t; const x: Int32 := 1; const x: Int32 := 2;");
    assert_eq!(codes(&duplicate), ["TDS-T0014"]);

    let shadow = analyze("unit app.t; const Int32: Int32 := 1;");
    assert_eq!(codes(&shadow), ["TDS-T0013"]);
}

#[test]
fn declaration_type_mismatches_have_exact_code() {
    let result = analyze("unit app.t; const x: Int32 := true;");
    assert_eq!(codes(&result), ["TDS-T0002"]);
}

#[test]
fn immutable_assignment_has_exact_code() {
    let result = analyze("unit app.t; const x: Int32 := 1; fn f() -> Void do x = 2; end");
    assert_eq!(codes(&result), ["TDS-T0004"]);
}

#[test]
fn out_of_range_literal_has_exact_code() {
    let result = analyze("unit app.t; const x: Int8 := 128;");
    assert_eq!(codes(&result), ["TDS-T0011"]);
}

#[test]
fn unknown_type_has_exact_code() {
    let result = analyze("unit app.t; const x: Nope := 1;");
    assert_eq!(codes(&result), ["TDS-T0001"]);
}

#[test]
fn calls_check_arity_labels_and_argument_types() {
    let arity = analyze("unit app.t; fn f(a: Int32) -> Void do end fn g() -> Void do f(); end");
    assert_eq!(codes(&arity), ["TDS-T0007"]);

    let label = analyze("unit app.t; fn f(a: Int32) -> Void do end fn g() -> Void do f(b: 1); end");
    assert_eq!(codes(&label), ["TDS-T0005"]);

    let argument = analyze("unit app.t; fn f(a: Int32) -> Void do end fn g() -> Void do f(true); end");
    assert_eq!(codes(&argument), ["TDS-T0002"]);
}

#[test]
fn operators_and_conditions_have_exact_codes() {
    let operands = analyze("unit app.t; const x: Int32 := true + 1;");
    assert_eq!(codes(&operands), ["TDS-T0008"]);

    let condition = analyze("unit app.t; fn f() -> Void do when 1 do end end");
    assert_eq!(codes(&condition), ["TDS-T0009"]);

    let branches = analyze("unit app.t; const x: Int32 := when true do 1 otherwise do \"s\" end;");
    assert_eq!(codes(&branches), ["TDS-T0015"]);
}

#[test]
fn non_void_functions_must_give_a_value() {
    let result = analyze("unit app.t; fn f() -> Int32 do end");
    assert_eq!(codes(&result), ["TDS-T0012"]);
}

#[test]
fn deferred_features_do_not_emit_false_errors() {
    for name in ["generics_options.tds", "effects.tds", "memory.tds"] {
        let result = analyze(&example(name));
        assert!(
            !codes(&result).contains(&"TDS-T0017"),
            "{} reported an unknown identifier: {:?}",
            name,
            result.diagnostics
        );
        assert!(
            !codes(&result).contains(&"TDS-T0001"),
            "{} reported an unknown type: {:?}",
            name,
            result.diagnostics
        );
        assert!(
            !codes(&result).contains(&"TDS-T0003"),
            "{} reported a spurious inference failure: {:?}",
            name,
            result.diagnostics
        );
    }
}

fn dummy_span() -> tds_lexer::Span {
    tds_lexer::Span::new(Location::new(1, 1, 0), Location::new(1, 1, 0))
}


#[test]
fn local_bindings_infer_and_shadow() {
    let result = analyze(
        "unit app.t; fn f() -> Void do var a := 1; const b: Int32 := 2; do var a: Text := \"s\"; end end",
    );
    assert!(result.is_ok(), "{:?}", result.diagnostics);

    let duplicate =
        analyze("unit app.t; fn f() -> Void do const x: Int32 := 1; var x: Int32 := 2; end");
    assert_eq!(codes(&duplicate), ["TDS-T0014"]);

    let shadow = analyze("unit app.t; const Int32: Int32 := 1;");
    assert_eq!(codes(&shadow), ["TDS-T0013"]);
}

#[test]
fn record_and_enum_members_reject_duplicate_names() {
    let record = analyze(
        "unit app.t; record R do x: Int8; x: Int32; end",
    );
    assert_eq!(codes(&record), ["TDS-T0014"]);

    let variant = analyze(
        "unit app.t; enum E do case A; case A; end",
    );
    assert_eq!(codes(&variant), ["TDS-T0014"]);
}

#[test]
fn generic_type_arguments_have_exact_arity() {
    let result = analyze(
        "unit app.t; record Box[T] do value: T; end fn f(b: Box[Int32, Int64]) -> Void do end",
    );
    assert_eq!(codes(&result), ["TDS-T0007"]);
}

#[test]
fn alias_cycles_degrade_without_hanging() {
    let result = analyze("unit app.t; type A = B; type B = A; fn f(a: A) -> Void do end");
    assert!(
        !codes(&result).contains(&"TDS-T0017"),
        "{:?}",
        result.diagnostics
    );
}


#[test]
fn mixed_width_arithmetic_has_type_mismatch_code() {
    let result = analyze(
        "unit app.t; var a: Int32 := 1; var b: Int64 := 2; const x: Int64 := a + b;",
    );
    assert_eq!(codes(&result), ["TDS-T0002"]);
}

#[test]
fn unary_operators_are_checked() {
    let neg = analyze("unit app.t; var a: UInt8 := 1; const x: UInt8 := -a;");
    assert_eq!(codes(&neg), ["TDS-T0008"]);

    let not = analyze("unit app.t; const x: Bool := not 1;");
    assert_eq!(codes(&not), ["TDS-T0008"]);
}

#[test]
fn forbidden_casts_have_type_mismatch_code() {
    let result = analyze("unit app.t; const x: Int32 := true as Int32;");
    assert_eq!(codes(&result), ["TDS-T0002"]);
}

#[test]
fn invalid_propagation_has_exact_code() {
    let result = analyze("unit app.t; fn f() -> Void do 1?; end");
    assert_eq!(codes(&result), ["TDS-T0010"]);
}

#[test]
fn member_and_index_rules_have_exact_codes() {
    let member = analyze("unit app.t; fn f() -> Void do 1 . foo; end");
    assert_eq!(codes(&member), ["TDS-T0005"]);

    let tuple = analyze("unit app.t; const x: Int32 := (1, 2) . 5;");
    assert_eq!(codes(&tuple), ["TDS-T0005"]);

    let multi = analyze("unit app.t; var a: Array[Int32] := [1]; var x: Int32 := a[0, 1];");
    assert_eq!(codes(&multi), ["TDS-T0008"]);
}

#[test]
fn collection_equality_is_not_defined() {
    let result = analyze(
        "unit app.t; var a: Array[Int32] := [1]; const b: Bool := a == a;",
    );
    assert_eq!(codes(&result), ["TDS-T0008"]);
}

#[test]
fn range_membership_and_payload_free_enum_ordering_are_defined() {
    let range = analyze(
        "unit app.t; fn f() -> Void do var r := 0 .. 10; when 5 in r do end end",
    );
    assert!(range.is_ok(), "{:?}", range.diagnostics);

    let ordering = analyze(
        "unit app.t; enum E do case A; case B; end const b: Bool := E.A < E.B;",
    );
    assert!(ordering.is_ok(), "{:?}", ordering.diagnostics);
}


#[test]
fn labeled_arguments_may_be_reordered() {
    let result = analyze(
        "unit app.t; fn f(a: Text, b: Int32) -> Void do end fn g() -> Void do f(b: 2, a: \"x\"); end",
    );
    assert!(result.is_ok(), "{:?}", result.diagnostics);
}

#[test]
fn inferred_returns_report_the_second_give() {
    let result = analyze(
        "unit app.t;\nfn f() do\n    give 1;\n    give \"s\";\nend\n",
    );
    assert_eq!(codes(&result), ["TDS-T0015"]);
    assert_eq!(result.diagnostics[0].span.start.line, 4);
}

#[test]
fn explicit_returns_are_checked() {
    let mismatch = analyze("unit app.t; fn f() -> Int32 do give true; end");
    assert_eq!(codes(&mismatch), ["TDS-T0012"]);

    let empty = analyze("unit app.t; fn f() -> Int32 do give; end");
    assert_eq!(codes(&empty), ["TDS-T0012"]);

    let fall_off = analyze(
        "unit app.t; fn f() -> Int32 do give 1; var x: Int32 := 2; end",
    );
    assert_eq!(codes(&fall_off), ["TDS-T0012"]);
}

#[test]
fn exhaustive_when_branches_satisfy_a_return() {
    let result = analyze(
        "unit app.t; fn f() -> Int32 do when true do give 1; otherwise do give 2; end end",
    );
    assert!(result.is_ok(), "{:?}", result.diagnostics);
}

#[test]
fn function_literals_are_typed() {
    let result = analyze(
        "unit app.t; fn f() -> Void do var g := fn(x: Int32) -> Int32 do give x * 2; end; end",
    );
    assert!(result.is_ok(), "{:?}", result.diagnostics);
}
