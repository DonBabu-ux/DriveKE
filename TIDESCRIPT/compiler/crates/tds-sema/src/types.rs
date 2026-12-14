//! The type representation used by the semantic analyser.
//!
//! This is the **foundational** type system of M0.2
//! ([`specification/TYPE_SYSTEM.md`](../../specification/TYPE_SYSTEM.md) §2):
//! primitives, user-declared nominal types (records, enums), structural
//! tuples and function types, the predeclared generic types, generic
//! parameters, ranges and borrows.
//!
//! Two rules from the approved specification shape everything here:
//!
//! * **No implicit conversions** (D27). Two types are compatible only when
//!   they are identical, or when the *source text* is a literal that adapts
//!   to the contextual type (§3). There is no int→float coercion and no
//!   subtyping (D28).
//! * **Predeclared names are infrastructure** (D30). They may not be
//!   shadowed by user bindings.

/// The predeclared primitive types (M0.2 §2.1).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Primitive {
    Int8,
    Int16,
    Int32,
    Int64,
    UInt8,
    UInt16,
    UInt32,
    UInt64,
    Float32,
    Float64,
    Bool,
    Text,
    Char,
    Void,
    Dynamic,
}

impl Primitive {
    /// The spelling of the type in TideScript source.
    pub fn name(self) -> &'static str {
        match self {
            Primitive::Int8 => "Int8",
            Primitive::Int16 => "Int16",
            Primitive::Int32 => "Int32",
            Primitive::Int64 => "Int64",
            Primitive::UInt8 => "UInt8",
            Primitive::UInt16 => "UInt16",
            Primitive::UInt32 => "UInt32",
            Primitive::UInt64 => "UInt64",
            Primitive::Float32 => "Float32",
            Primitive::Float64 => "Float64",
            Primitive::Bool => "Bool",
            Primitive::Text => "Text",
            Primitive::Char => "Char",
            Primitive::Void => "Void",
            Primitive::Dynamic => "Dynamic",
        }
    }

    /// Every primitive, in specification order.
    pub fn all() -> &'static [Primitive] {
        &[
            Primitive::Int8,
            Primitive::Int16,
            Primitive::Int32,
            Primitive::Int64,
            Primitive::UInt8,
            Primitive::UInt16,
            Primitive::UInt32,
            Primitive::UInt64,
            Primitive::Float32,
            Primitive::Float64,
            Primitive::Bool,
            Primitive::Text,
            Primitive::Char,
            Primitive::Void,
            Primitive::Dynamic,
        ]
    }

    /// Signed and unsigned integer types.
    pub fn is_integer(self) -> bool {
        matches!(
            self,
            Primitive::Int8
                | Primitive::Int16
                | Primitive::Int32
                | Primitive::Int64
                | Primitive::UInt8
                | Primitive::UInt16
                | Primitive::UInt32
                | Primitive::UInt64
        )
    }

    /// Signed integer types only (unary `-` is not defined for unsigned).
    pub fn is_signed_integer(self) -> bool {
        matches!(
            self,
            Primitive::Int8 | Primitive::Int16 | Primitive::Int32 | Primitive::Int64
        )
    }

    /// IEEE-754 floating-point types.
    pub fn is_float(self) -> bool {
        matches!(self, Primitive::Float32 | Primitive::Float64)
    }

    /// Any numeric type (integer or float).
    pub fn is_numeric(self) -> bool {
        self.is_integer() || self.is_float()
    }

    /// The inclusive value range of an integer type, as `(min, max)`.
    ///
    /// `None` for the non-integer primitives.
    pub fn integer_range(self) -> Option<(i128, i128)> {
        Some(match self {
            Primitive::Int8 => (i8::MIN as i128, i8::MAX as i128),
            Primitive::Int16 => (i16::MIN as i128, i16::MAX as i128),
            Primitive::Int32 => (i32::MIN as i128, i32::MAX as i128),
            Primitive::Int64 => (i64::MIN as i128, i64::MAX as i128),
            Primitive::UInt8 => (0, u8::MAX as i128),
            Primitive::UInt16 => (0, u16::MAX as i128),
            Primitive::UInt32 => (0, u32::MAX as i128),
            Primitive::UInt64 => (0, u64::MAX as i128),
            _ => return None,
        })
    }

    /// The largest finite value of a float type.
    pub fn float_max(self) -> Option<f64> {
        match self {
            Primitive::Float32 => Some(f32::MAX as f64),
            Primitive::Float64 => Some(f64::MAX),
            _ => None,
        }
    }
}

/// A TideScript type.
#[derive(Clone, Debug, PartialEq)]
pub enum Type {
    /// A predeclared primitive.
    Primitive(Primitive),
    /// A user-declared record or enum — **nominal** identity (D28).
    Named {
        unit: String,
        name: String,
        args: Vec<Type>,
    },
    /// A tuple type — **structural**.
    Tuple(Vec<Type>),
    /// A function type — **structural**; parameter names are not part of it.
    Function {
        params: Vec<Type>,
        ret: Box<Type>,
    },
    /// A predeclared generic type: `Array[T]`, `Option[T]`, `Capability[K]`, …
    Generic {
        name: String,
        args: Vec<Type>,
    },
    /// A generic type parameter (`T`).
    Param(String),
    /// A range over an integer type.
    Range(Box<Type>),
    /// A borrow: `&T` (`mutable == false`) or `&mut T`.
    Borrow {
        mutable: bool,
        inner: Box<Type>,
    },
    /// The type could not be determined.
    ///
    /// `Unknown` means "the checker deliberately did not look": the construct
    /// belongs to a deferred feature (generics, the memory model, the effect
    /// system, the standard library) or an earlier error already made the
    /// type meaningless. Every rule that would compare types skips when one
    /// side is `Unknown`, so a deferred feature never produces a false
    /// positive — and never a false "this is fine" claim either: the CLI
    /// reports which checks were not performed.
    Unknown,
}

impl Type {
    /// A short human-readable name, used in diagnostic messages.
    pub fn display(&self) -> String {
        match self {
            Type::Primitive(primitive) => primitive.name().to_string(),
            Type::Named { name, args, .. } => {
                if args.is_empty() {
                    name.clone()
                } else {
                    let rendered = args
                        .iter()
                        .map(|arg| arg.display())
                        .collect::<Vec<_>>()
                        .join(", ");
                    format!("{}[{}]", name, rendered)
                }
            }
            Type::Tuple(elements) => {
                let rendered = elements
                    .iter()
                    .map(|element| element.display())
                    .collect::<Vec<_>>()
                    .join(", ");
                format!("({},)", rendered)
            }
            Type::Function { params, ret } => {
                let rendered = params
                    .iter()
                    .map(|param| param.display())
                    .collect::<Vec<_>>()
                    .join(", ");
                format!("fn({}) -> {}", rendered, ret.display())
            }
            Type::Generic { name, args } => {
                let rendered = args
                    .iter()
                    .map(|arg| arg.display())
                    .collect::<Vec<_>>()
                    .join(", ");
                format!("{}[{}]", name, rendered)
            }
            Type::Param(name) => name.clone(),
            Type::Range(inner) => format!("Range[{}]", inner.display()),
            Type::Borrow { mutable, inner } => {
                if *mutable {
                    format!("&mut {}", inner.display())
                } else {
                    format!("&{}", inner.display())
                }
            }
            Type::Unknown => "<unknown>".to_string(),
        }
    }

    /// True when the type is deliberately undetermined.
    pub fn is_unknown(&self) -> bool {
        matches!(self, Type::Unknown)
    }

    /// The value type behind a borrow (`&T` → `T`).
    pub fn deref(&self) -> &Type {
        match self {
            Type::Borrow { inner, .. } => inner.deref(),
            other => other,
        }
    }

    /// The primitive behind this type, if it is one.
    pub fn as_primitive(&self) -> Option<Primitive> {
        match self {
            Type::Primitive(primitive) => Some(*primitive),
            _ => None,
        }
    }
}

/// Is a value of type `found` usable where `expected` is wanted?
///
/// This is M0.2 §2.3 *compatibility*. It is deliberately strict:
///
/// 1. identical types are compatible;
/// 2. `Unknown` on either side is compatible — the checker did not look, so
///    it does not claim a mismatch;
/// 3. nothing else is compatible. Literal adaptation is **not** handled here:
///    it happens while the literal is typed, because it depends on the
///    literal's written value (D25).
pub fn compatible(expected: &Type, found: &Type) -> bool {
    if expected.is_unknown() || found.is_unknown() {
        return true;
    }
    match (expected, found) {
        (Type::Primitive(a), Type::Primitive(b)) => a == b,
        (
            Type::Named {
                unit: unit_a,
                name: name_a,
                args: args_a,
            },
            Type::Named {
                unit: unit_b,
                name: name_b,
                args: args_b,
            },
        ) => {
            unit_a == unit_b
                && name_a == name_b
                && args_a.len() == args_b.len()
                && args_a
                    .iter()
                    .zip(args_b.iter())
                    .all(|(a, b)| compatible(a, b))
        }
        (Type::Tuple(a), Type::Tuple(b)) => {
            a.len() == b.len() && a.iter().zip(b.iter()).all(|(x, y)| compatible(x, y))
        }
        (
            Type::Function {
                params: params_a,
                ret: ret_a,
            },
            Type::Function {
                params: params_b,
                ret: ret_b,
            },
        ) => {
            params_a.len() == params_b.len()
                && params_a
                    .iter()
                    .zip(params_b.iter())
                    .all(|(a, b)| compatible(a, b))
                && compatible(ret_a, ret_b)
        }
        (
            Type::Generic {
                name: name_a,
                args: args_a,
            },
            Type::Generic {
                name: name_b,
                args: args_b,
            },
        ) => {
            name_a == name_b
                && args_a.len() == args_b.len()
                && args_a
                    .iter()
                    .zip(args_b.iter())
                    .all(|(a, b)| compatible(a, b))
        }
        (Type::Param(a), Type::Param(b)) => a == b,
        (Type::Range(a), Type::Range(b)) => compatible(a, b),
        (
            Type::Borrow {
                mutable: mutable_a,
                inner: inner_a,
            },
            Type::Borrow {
                mutable: mutable_b,
                inner: inner_b,
            },
        ) => mutable_a == mutable_b && compatible(inner_a, inner_b),
        _ => false,
    }
}

/// Parse an integer literal's written text into its value.
///
/// The lexer has already validated the *shape* of the literal; this only
/// recovers its value so the checker can ask "does it fit `Int8`?"
/// (M0.2 §3, `TDS-T0011`). Radix prefixes and `_` separators are handled
/// (SYNTAX.md §8.4).
pub fn parse_int_literal(text: &str) -> Option<i128> {
    let cleaned: String = text.chars().filter(|c| *c != '_').collect();
    let (radix, digits) = if let Some(rest) = cleaned.strip_prefix("0x") {
        (16, rest)
    } else if let Some(rest) = cleaned.strip_prefix("0X") {
        (16, rest)
    } else if let Some(rest) = cleaned.strip_prefix("0b") {
        (2, rest)
    } else if let Some(rest) = cleaned.strip_prefix("0B") {
        (2, rest)
    } else if let Some(rest) = cleaned.strip_prefix("0o") {
        (8, rest)
    } else if let Some(rest) = cleaned.strip_prefix("0O") {
        (8, rest)
    } else {
        (10, cleaned.as_str())
    };
    if digits.is_empty() {
        return None;
    }
    i128::from_str_radix(digits, radix).ok()
}

/// Parse a float literal's written text into its value.
pub fn parse_float_literal(text: &str) -> Option<f64> {
    let cleaned: String = text.chars().filter(|c| *c != '_').collect();
    cleaned.parse::<f64>().ok()
}

/// Does an integer literal with this value fit into the primitive?
pub fn integer_literal_fits(primitive: Primitive, value: i128) -> bool {
    match primitive.integer_range() {
        Some((min, max)) => value >= min && value <= max,
        None => false,
    }
}

/// Does a float literal with this value fit into the primitive?
///
/// M0.2 §3: a float literal adapts to `Float32` only when it is
/// representable; an overflow to infinity is an error (`TDS-T0011`).
pub fn float_literal_fits(primitive: Primitive, value: f64) -> bool {
    match primitive.float_max() {
        Some(max) => value.is_finite() && value.abs() <= max,
        None => false,
    }
}
