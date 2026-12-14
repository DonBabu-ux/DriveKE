//! The predeclared names and the recognised standard-library surface.
//!
//! Two different things live here, and the difference matters:
//!
//! * **Predeclared names** are part of the language. M0.2 §2.1/§2.2/§7 and
//!   §9 fix them: the primitive types, the container and option types
//!   (`Array`, `List`, `Set`, `Map`, `Option`, `Result`), `Dynamic`,
//!   `Capability[K]`, `Secret[T]`, `RawPtr[T]`, and the constructors
//!   `some`/`ok`/`err`. They may not be shadowed (D30).
//! * **Recognised standard-library declarations** are *signatures only*. The
//!   standard library's API surface is **not specified** anywhere in the M0
//!   documents, so this module carries only what an approved document
//!   already fixes:
//!
//!   | Declaration | Source |
//!   |---|---|
//!   | `request` / `verify` / `revoke` | SECURITY_MODEL.md §3.2, D77 |
//!   | `reveal` / `redact` | SECURITY_MODEL.md §5, D48 |
//!   | `addr_of`, `ptr_null`, `ptr_read`, `ptr_write`, `ptr_offset`, `ptr_is_null` | MEMORY_MODEL.md §9, D76 |
//!   | `core.console.print` / `.println` | TOOLCHAIN.md — the console used by the examples |
//!
//! A signature here is **not** an implementation: there is no runtime, no
//! `rtlib`, and `console.print` prints nothing. Recognising a symbol only
//! means the type checker can say something about it.

use tds_lexer::{Location, Span};

use crate::symbols::{FunctionSignature, ParamInfo, TypeDecl};
use crate::types::{Primitive, Type};

/// The predeclared generic types and how many type arguments they take.
pub const PREDECLARED_GENERICS: &[(&str, usize)] = &[
    ("Array", 1),
    ("List", 1),
    ("Set", 1),
    ("Map", 2),
    ("Option", 1),
    ("Result", 2),
    ("Capability", 1),
    ("Secret", 1),
    ("RawPtr", 1),
];

/// True when `name` is a predeclared name that user code may not shadow
/// (D30, `TDS-T0013`).
pub fn is_predeclared_name(name: &str) -> bool {
    Primitive::all().iter().any(|primitive| primitive.name() == name)
        || PREDECLARED_GENERICS
            .iter()
            .any(|(generic, _)| *generic == name)
        || matches!(name, "some" | "ok" | "err")
}

/// The predeclared type declarations, ready to be entered into the unit scope.
pub fn predeclared_types() -> Vec<(String, TypeDecl)> {
    let mut out = Vec::new();
    for primitive in Primitive::all() {
        out.push((
            primitive.name().to_string(),
            TypeDecl::Predeclared {
                name: primitive.name().to_string(),
                arity: 0,
            },
        ));
    }
    for (name, arity) in PREDECLARED_GENERICS {
        out.push((
            (*name).to_string(),
            TypeDecl::Predeclared {
                name: (*name).to_string(),
                arity: *arity,
            },
        ));
    }
    out
}

/// A placeholder span for the built-in declarations, which have no source
/// location of their own.
fn dummy_span() -> Span {
    Span::new(Location::new(1, 1, 0), Location::new(1, 1, 0))
}

/// A helper to build a parameter list.
fn params(names: &[(&str, Type)]) -> Vec<ParamInfo> {
    names
        .iter()
        .map(|(name, ty)| ParamInfo {
            name: (*name).to_string(),
            ty: ty.clone(),
            span: dummy_span(),
        })
        .collect()
}

/// The predeclared *functions* — the constructors and the fixed prelude API.
pub fn predeclared_functions() -> Vec<FunctionSignature> {
    let void = Type::Primitive(Primitive::Void);
    let boolean = Type::Primitive(Primitive::Bool);
    let text = Type::Primitive(Primitive::Text);
    let unknown = Type::Unknown;

    let mut out = Vec::new();

    // --- Option / Result constructors (M0.2 §7.1, D29) -------------------
    out.push(FunctionSignature {
        name: "some".to_string(),
        params: params(&[("value", unknown.clone())]),
        ret: Type::Generic {
            name: "Option".to_string(),
            args: vec![unknown.clone()],
        },
        explicit_return: true,
        type_params: vec![],
        variadic: false,
        span: dummy_span(),
    });
    out.push(FunctionSignature {
        name: "ok".to_string(),
        params: params(&[("value", unknown.clone())]),
        ret: Type::Generic {
            name: "Result".to_string(),
            args: vec![unknown.clone(), unknown.clone()],
        },
        explicit_return: true,
        type_params: vec![],
        variadic: false,
        span: dummy_span(),
    });
    out.push(FunctionSignature {
        name: "err".to_string(),
        params: params(&[("error", unknown.clone())]),
        ret: Type::Generic {
            name: "Result".to_string(),
            args: vec![unknown.clone(), unknown.clone()],
        },
        explicit_return: true,
        type_params: vec![],
        variadic: false,
        span: dummy_span(),
    });

    // --- capabilities (SECURITY_MODEL.md §3.2, D77) ---------------------
    out.push(FunctionSignature {
        name: "request".to_string(),
        params: params(&[("kind", unknown.clone())]),
        ret: Type::Generic {
            name: "Capability".to_string(),
            args: vec![unknown.clone()],
        },
        explicit_return: true,
        type_params: vec![],
        variadic: true,
        span: dummy_span(),
    });
    out.push(FunctionSignature {
        name: "verify".to_string(),
        params: params(&[("capability", unknown.clone()), ("action", unknown.clone())]),
        ret: boolean.clone(),
        explicit_return: true,
        type_params: vec![],
        variadic: false,
        span: dummy_span(),
    });
    out.push(FunctionSignature {
        name: "revoke".to_string(),
        params: params(&[("capability", unknown.clone())]),
        ret: void.clone(),
        explicit_return: true,
        type_params: vec![],
        variadic: false,
        span: dummy_span(),
    });

    // --- secrets (SECURITY_MODEL.md §5, D48) ----------------------------
    out.push(FunctionSignature {
        name: "reveal".to_string(),
        params: params(&[("secret", unknown.clone())]),
        ret: unknown.clone(),
        explicit_return: true,
        type_params: vec![],
        variadic: false,
        span: dummy_span(),
    });
    out.push(FunctionSignature {
        name: "redact".to_string(),
        params: params(&[("secret", unknown.clone())]),
        ret: text.clone(),
        explicit_return: true,
        type_params: vec![],
        variadic: false,
        span: dummy_span(),
    });

    // --- raw pointers (MEMORY_MODEL.md §9, D76) --------------------------
    let raw_ptr = |inner: Type| Type::Generic {
        name: "RawPtr".to_string(),
        args: vec![inner],
    };
    out.push(FunctionSignature {
        name: "addr_of".to_string(),
        params: params(&[("place", unknown.clone())]),
        ret: raw_ptr(unknown.clone()),
        explicit_return: true,
        type_params: vec![],
        variadic: false,
        span: dummy_span(),
    });
    out.push(FunctionSignature {
        name: "ptr_null".to_string(),
        params: params(&[]),
        ret: raw_ptr(unknown.clone()),
        explicit_return: true,
        type_params: vec![],
        variadic: false,
        span: dummy_span(),
    });
    out.push(FunctionSignature {
        name: "ptr_read".to_string(),
        params: params(&[("pointer", unknown.clone())]),
        ret: unknown.clone(),
        explicit_return: true,
        type_params: vec![],
        variadic: false,
        span: dummy_span(),
    });
    out.push(FunctionSignature {
        name: "ptr_write".to_string(),
        params: params(&[("pointer", unknown.clone()), ("value", unknown.clone())]),
        ret: void.clone(),
        explicit_return: true,
        type_params: vec![],
        variadic: false,
        span: dummy_span(),
    });
    out.push(FunctionSignature {
        name: "ptr_offset".to_string(),
        params: params(&[("pointer", unknown.clone()), ("count", unknown.clone())]),
        ret: raw_ptr(unknown.clone()),
        explicit_return: true,
        type_params: vec![],
        variadic: false,
        span: dummy_span(),
    });
    out.push(FunctionSignature {
        name: "ptr_is_null".to_string(),
        params: params(&[("pointer", unknown.clone())]),
        ret: boolean.clone(),
        explicit_return: true,
        type_params: vec![],
        variadic: false,
        span: dummy_span(),
    });

    out
}

/// A standard-library unit whose members are known.
pub struct BuiltinUnit {
    pub path: &'static str,
    pub members: Vec<FunctionSignature>,
}

/// The standard-library units this compiler recognises.
pub fn builtin_units() -> Vec<BuiltinUnit> {
    let text = Type::Primitive(Primitive::Text);
    let void = Type::Primitive(Primitive::Void);

    vec![BuiltinUnit {
        path: "core.console",
        members: vec![
            FunctionSignature {
                name: "print".to_string(),
                params: params(&[("text", text.clone())]),
                ret: void.clone(),
                explicit_return: true,
                type_params: vec![],
                variadic: false,
                span: dummy_span(),
            },
            FunctionSignature {
                name: "println".to_string(),
                params: params(&[("text", text.clone())]),
                ret: void,
                explicit_return: true,
                type_params: vec![],
                variadic: false,
                span: dummy_span(),
            },
        ],
    }]
}

/// Find a recognised standard-library unit by its dotted path.
pub fn find_builtin_unit(path: &str) -> Option<&'static BuiltinUnit> {
    // `builtin_units()` builds its vectors on every call, so the lookup is
    // done against a leaked static to keep the returned reference stable.
    static UNITS: std::sync::OnceLock<Vec<BuiltinUnit>> = std::sync::OnceLock::new();
    let units = UNITS.get_or_init(builtin_units);
    units.iter().find(|unit| unit.path == path)
}
