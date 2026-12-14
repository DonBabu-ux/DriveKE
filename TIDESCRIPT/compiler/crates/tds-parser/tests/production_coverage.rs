//! The M2 acceptance criterion, checked mechanically.
//!
//! `specification/COMPILER_READINESS.md` §7.1 requires that **every EBNF
//! production has a Rust function and an AST node**. This test reads
//! `specification/GRAMMAR.ebnf`, extracts the production names, and checks
//! that each one is actually implemented:
//!
//! * a **syntactic** production (sections 1–8) must have a parser function
//!   of the same name and an AST node type of the same name;
//! * a **lexical** production (section 9) must be produced by the lexer.
//!
//! The check is a source-level check on purpose: it is what makes the
//! "one function per production" claim falsifiable instead of aspirational.

use std::fs;
use std::path::{Path, PathBuf};

/// The AST node each syntactic production is represented by.
///
/// Productions that produce a list share the node of their element type
/// (`param_list` → `Param`); productions that are a syntactic form of an
/// existing node share it too (`stop_statement` → `Stmt`).
const AST_NODES: &[(&str, &str)] = &[
    ("unit_file", "Unit"),
    ("unit_decl", "Ident"),
    ("dotted_identifier", "Ident"),
    ("import_decl", "Import"),
    ("top_decl", "Item"),
    ("visibility", "Visibility"),
    ("type_alias", "TypeAliasDecl"),
    ("const_decl", "ConstDecl"),
    ("var_decl", "VarDecl"),
    ("fn_decl", "FnDecl"),
    ("effect_list", "EffectList"),
    ("effect_ref", "EffectRef"),
    ("param_list", "Param"),
    ("param", "Param"),
    ("type_params", "Ident"),
    ("fn_body", "Block"),
    ("record_decl", "RecordDecl"),
    ("record_member", "RecordMember"),
    ("field_decl", "FieldDecl"),
    ("method_decl", "FnDecl"),
    ("enum_decl", "EnumDecl"),
    ("enum_variant", "EnumVariant"),
    ("payload_list", "NamedPayload"),
    ("named_payload", "NamedPayload"),
    ("security_decl", "SecurityDecl"),
    ("foreign_decl", "ForeignDecl"),
    ("security_clause", "SecurityClause"),
    ("default_clause", "SecurityClause"),
    ("permission_clause", "SecurityClause"),
    ("capability_path", "Ident"),
    ("capability_param", "CapabilityParam"),
    ("statement", "Stmt"),
    ("local_var_decl", "LocalBinding"),
    ("local_const_decl", "LocalBinding"),
    ("assignment", "AssignStmt"),
    ("lvalue", "Expr"),
    ("member_or_index", "Expr"),
    ("assign_op", "AssignOp"),
    ("expression_statement", "ExprStmt"),
    ("give_statement", "GiveStmt"),
    ("stop_statement", "Stmt"),
    ("next_statement", "Stmt"),
    ("block_statement", "Block"),
    ("unsafe_block", "Block"),
    ("defer_statement", "Block"),
    ("arena_statement", "Block"),
    ("when_statement", "WhenStmt"),
    ("when_clause", "WhenClause"),
    ("while_statement", "WhileStmt"),
    ("loop_statement", "LoopStmt"),
    ("for_statement", "ForStmt"),
    ("each_statement", "EachStmt"),
    ("expression", "Expr"),
    ("or_expr", "Expr"),
    ("and_expr", "Expr"),
    ("comparison", "Expr"),
    ("compare_op", "BinaryOp"),
    ("range_expr", "Expr"),
    ("range_op", "BinaryOp"),
    ("bit_or_expr", "Expr"),
    ("bit_xor_expr", "Expr"),
    ("bit_and_expr", "Expr"),
    ("shift_expr", "Expr"),
    ("additive", "Expr"),
    ("multiplicative", "Expr"),
    ("unary_expr", "Expr"),
    ("borrow_expr", "Expr"),
    ("cast_expr", "Expr"),
    ("postfix_expr", "Expr"),
    ("postfix_op", "Expr"),
    ("index_suffix", "Expr"),
    ("arg_list", "Argument"),
    ("argument", "Argument"),
    ("primary_expr", "Expr"),
    ("allocation_expr", "Expr"),
    ("when_expr", "WhenExpr"),
    ("when_expr_tail", "WhenExprBranch"),
    ("array_literal", "Expr"),
    ("fn_literal", "FnLiteral"),
    ("unit_literal", "Expr"),
    ("paren_expr", "Expr"),
    ("tuple_expr", "Expr"),
    ("literal", "Literal"),
    ("bool_literal", "Literal"),
    ("none_literal", "Literal"),
    ("type_expr", "TypeExpr"),
    ("type_atom", "TypeExpr"),
    ("type_name", "TypeExpr"),
    ("type_args", "TypeExpr"),
    ("tuple_type", "TypeExpr"),
    ("paren_type", "TypeExpr"),
    ("fn_type", "TypeExpr"),
];

/// The lexical productions, and where the lexer implements them.
///
/// A lexical production has no parser function and no AST node: the lexer
/// turns it into a token. The right-hand side names the lexer item that
/// covers it, so the table cannot silently drift away from the code.
const LEXICAL_PRODUCTIONS: &[(&str, &str)] = &[
    ("shebang", "shebang"),
    ("identifier", "identifier"),
    ("ident_start", "identifier"),
    ("ident_continue", "identifier"),
    ("int_literal", "number"),
    ("dec_int", "number"),
    ("hex_literal", "number"),
    ("bin_literal", "number"),
    ("oct_literal", "number"),
    ("dec_digit", "number"),
    ("hex_digit", "number"),
    ("bin_digit", "number"),
    ("oct_digit", "number"),
    ("float_literal", "number"),
    ("float_tail", "number"),
    ("dec_digits", "number"),
    ("exponent", "number"),
    ("text_literal", "text"),
    ("char_literal", "character"),
    ("text_char", "text"),
    ("escape_sequence", "escape"),
    ("unicode_escape", "escape"),
    ("ws_or_comment", "trivia"),
    ("whitespace", "trivia"),
    ("line_comment", "trivia"),
    ("doc_comment", "trivia"),
    ("block_comment", "trivia"),
];

fn project_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
        .join("..")
}

fn grammar() -> String {
    fs::read_to_string(project_root().join("specification").join("GRAMMAR.ebnf"))
        .expect("GRAMMAR.ebnf is readable")
}

fn parser_source() -> String {
    fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("src")
            .join("parser.rs"),
    )
    .expect("the parser source is readable")
}

fn ast_source() -> String {
    fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("..")
            .join("tds-ast")
            .join("src")
            .join("lib.rs"),
    )
    .expect("the AST source is readable")
}

fn lexer_source() -> String {
    fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("..")
            .join("tds-lexer")
            .join("src")
            .join("lexer.rs"),
    )
    .expect("the lexer source is readable")
}

/// Extract the production names from the EBNF, in file order.
///
/// A production starts at the beginning of a line with `name =`; the section
/// is tracked from the `(* ==== N. TITLE ==== *)` banner comments.
fn productions(grammar: &str) -> Vec<(u32, String)> {
    let mut section = 0u32;
    let mut found = Vec::new();
    for line in grammar.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with("(* ====") {
            // `(* ============================ 1. COMPILATION UNIT ===== *)`
            let digits: String = trimmed
                .chars()
                .skip_while(|c| !c.is_ascii_digit())
                .take_while(|c| c.is_ascii_digit())
                .collect();
            if let Ok(number) = digits.parse::<u32>() {
                section = number;
            }
            continue;
        }
        // A production definition: `name = ...` at the start of a line.
        let mut chars = trimmed.chars();
        let mut name = String::new();
        for c in chars.by_ref() {
            if c.is_ascii_lowercase() || c == '_' {
                name.push(c);
            } else {
                break;
            }
        }
        if name.is_empty() {
            continue;
        }
        // The definition sign must follow the name directly.
        let rest = trimmed[name.len()..].trim_start();
        if rest.starts_with('=') {
            found.push((section, name));
        }
    }
    found
}

#[test]
fn the_grammar_declares_the_expected_number_of_productions() {
    let found = productions(&grammar());
    assert_eq!(
        found.len(),
        119,
        "GRAMMAR.ebnf changed shape — review this test and the tables above"
    );
}

#[test]
fn every_syntactic_production_has_a_parser_function() {
    let grammar = grammar();
    let parser = parser_source();
    let mut missing = Vec::new();

    for (section, name) in productions(&grammar) {
        if section == 9 {
            continue; // lexical
        }
        if name == "shebang" {
            continue; // lexical, but declared in section 1
        }
        let needle = format!("fn {}(", name);
        if !parser.contains(&needle) {
            missing.push(format!("{} (section {})", name, section));
        }
    }

    assert!(
        missing.is_empty(),
        "these EBNF productions have no parser function of the same name: {}",
        missing.join(", ")
    );
}

#[test]
fn every_syntactic_production_has_an_ast_node() {
    let grammar = grammar();
    let ast = ast_source();
    let mut missing = Vec::new();

    for (section, name) in productions(&grammar) {
        if section == 9 || name == "shebang" {
            continue;
        }
        let Some((_, node)) = AST_NODES.iter().find(|(production, _)| *production == name) else {
            missing.push(format!("{} (no AST node declared)", name));
            continue;
        };
        let declaration = format!("pub struct {} ", node);
        let enum_declaration = format!("pub enum {} ", node);
        if !ast.contains(&declaration) && !ast.contains(&enum_declaration) {
            missing.push(format!("{} -> {}", name, node));
        }
    }

    assert!(
        missing.is_empty(),
        "these EBNF productions have no AST node: {}",
        missing.join(", ")
    );
}

#[test]
fn the_ast_node_table_covers_every_syntactic_production() {
    let grammar = grammar();
    let declared: Vec<String> = productions(&grammar)
        .into_iter()
        .filter(|(section, name)| *section != 9 && name != "shebang")
        .map(|(_, name)| name)
        .collect();
    let covered: Vec<&str> = AST_NODES.iter().map(|(name, _)| *name).collect();

    let mut undeclared: Vec<&str> = declared
        .iter()
        .map(|name| name.as_str())
        .filter(|name| !covered.contains(name))
        .collect();
    let mut stale: Vec<&str> = covered
        .iter()
        .copied()
        .filter(|name| !declared.iter().any(|d| d == name))
        .collect();
    undeclared.sort();
    stale.sort();

    assert!(
        undeclared.is_empty(),
        "these productions have no entry in the AST node table: {:?}",
        undeclared
    );
    assert!(
        stale.is_empty(),
        "the AST node table names productions that no longer exist: {:?}",
        stale
    );
}

#[test]
fn every_lexical_production_is_produced_by_the_lexer() {
    let grammar = grammar();
    let lexer = lexer_source();
    let mut missing = Vec::new();

    for (section, name) in productions(&grammar) {
        if section != 9 && name != "shebang" {
            continue;
        }
        let Some((_, implementation)) = LEXICAL_PRODUCTIONS
            .iter()
            .find(|(production, _)| *production == name)
        else {
            missing.push(format!("{} (no lexer mapping declared)", name));
            continue;
        };
        if !lexer.contains(implementation) {
            missing.push(format!("{} -> {}", name, implementation));
        }
    }

    assert!(
        missing.is_empty(),
        "these lexical productions are not produced by the lexer: {}",
        missing.join(", ")
    );
}

#[test]
fn the_lexical_table_covers_every_lexical_production() {
    let grammar = grammar();
    let declared: Vec<String> = productions(&grammar)
        .into_iter()
        .filter(|(section, name)| *section == 9 || name == "shebang")
        .map(|(_, name)| name)
        .collect();
    let covered: Vec<&str> = LEXICAL_PRODUCTIONS
        .iter()
        .map(|(name, _)| *name)
        .collect();

    let mut undeclared: Vec<&str> = declared
        .iter()
        .map(|name| name.as_str())
        .filter(|name| !covered.contains(name))
        .collect();
    let mut stale: Vec<&str> = covered
        .iter()
        .copied()
        .filter(|name| !declared.iter().any(|d| d == name))
        .collect();
    undeclared.sort();
    stale.sort();

    assert!(
        undeclared.is_empty(),
        "these lexical productions have no entry in the lexical table: {:?}",
        undeclared
    );
    assert!(
        stale.is_empty(),
        "the lexical table names productions that no longer exist: {:?}",
        stale
    );
}
