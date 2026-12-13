//! `tide.toml` — the TideScript project manifest.
//!
//! M1 defines the manifest **format** and a reader for it. Only the subset
//! TideScript needs is supported; anything else is reported as an error
//! rather than silently ignored.
//!
//! ```toml
//! [package]
//! name = "demo"
//! version = "0.1.0"
//! entry = "app.main"
//!
//! [dependencies]
//! core = "0.2.0"
//! helpers = { path = "../helpers" }
//!
//! [sandbox]
//! default = "deny"
//! ```

use std::collections::BTreeMap;
use std::fmt;
use std::path::{Path, PathBuf};

/// A manifest value.
#[derive(Clone, Debug, PartialEq)]
pub enum Value {
    Str(String),
    Int(i64),
    Float(f64),
    Bool(bool),
    Array(Vec<Value>),
    Table(BTreeMap<String, Value>),
}

impl Value {
    pub fn as_str(&self) -> Option<&str> {
        match self {
            Value::Str(s) => Some(s),
            _ => None,
        }
    }

    pub fn as_table(&self) -> Option<&BTreeMap<String, Value>> {
        match self {
            Value::Table(table) => Some(table),
            _ => None,
        }
    }
}

/// The `[package]` table.
#[derive(Clone, Debug, PartialEq)]
pub struct Package {
    pub name: String,
    pub version: Option<String>,
    /// The entry unit, e.g. `app.main`.
    pub entry: Option<String>,
}

/// A parsed manifest.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Manifest {
    pub package: Option<Package>,
    pub dependencies: BTreeMap<String, Value>,
    pub sandbox: BTreeMap<String, Value>,
    /// The file this manifest was read from.
    pub path: PathBuf,
}

/// A manifest error, with the line it occurred on.
#[derive(Clone, Debug, PartialEq)]
pub struct ManifestError {
    pub line: usize,
    pub message: String,
}

impl fmt::Display for ManifestError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "line {}: {}", self.line, self.message)
    }
}

impl std::error::Error for ManifestError {}

impl Manifest {
    /// Read and parse a manifest file.
    pub fn load(path: &Path) -> Result<Manifest, ManifestError> {
        let text = std::fs::read_to_string(path)
            .map_err(|err| ManifestError {
                line: 0,
                message: format!("cannot read {}: {}", path.display(), err),
            })?;
        let mut manifest = parse(&text)?;
        manifest.path = path.to_path_buf();
        manifest.validate()?;
        Ok(manifest)
    }

    /// Check the semantic requirements a manifest must satisfy.
    pub fn validate(&self) -> Result<(), ManifestError> {
        let Some(package) = &self.package else {
            return Err(ManifestError {
                line: 0,
                message: "manifest is missing the `[package]` table".to_string(),
            });
        };
        if package.name.trim().is_empty() {
            return Err(ManifestError {
                line: 0,
                message: "`[package] name` must not be empty".to_string(),
            });
        }
        Ok(())
    }

    /// The entry unit, if the manifest declares one.
    pub fn entry_unit(&self) -> Option<&str> {
        self.package.as_ref().and_then(|p| p.entry.as_deref())
    }
}

/// Parse the supported TOML subset.
pub fn parse(text: &str) -> Result<Manifest, ManifestError> {
    let mut manifest = Manifest::default();
    let mut table: Vec<String> = Vec::new();

    for (index, raw_line) in text.lines().enumerate() {
        let line_number = index + 1;
        let line = strip_comment(raw_line).trim();
        if line.is_empty() {
            continue;
        }

        if line.starts_with('[') {
            if !line.ends_with(']') {
                return Err(ManifestError {
                    line: line_number,
                    message: "unterminated table header".to_string(),
                });
            }
            let name = line[1..line.len() - 1].trim();
            if name.is_empty() {
                return Err(ManifestError {
                    line: line_number,
                    message: "empty table header".to_string(),
                });
            }
            table = name.split('.').map(|part| part.trim().to_string()).collect();
            continue;
        }

        let Some((key, value_text)) = line.split_once('=') else {
            return Err(ManifestError {
                line: line_number,
                message: format!("expected `key = value`, found `{}`", line),
            });
        };
        let key = key.trim().to_string();
        if key.is_empty() {
            return Err(ManifestError {
                line: line_number,
                message: "empty key".to_string(),
            });
        }
        let value = parse_value(value_text.trim(), line_number)?;

        match table.first().map(|s| s.as_str()) {
            Some("package") => {
                let entry = manifest.package.get_or_insert(Package {
                    name: String::new(),
                    version: None,
                    entry: None,
                });
                match key.as_str() {
                    "name" => entry.name = value.as_str().unwrap_or_default().to_string(),
                    "version" => entry.version = value.as_str().map(|s| s.to_string()),
                    "entry" => entry.entry = value.as_str().map(|s| s.to_string()),
                    other => {
                        return Err(ManifestError {
                            line: line_number,
                            message: format!("unknown key `{}` in `[package]`", other),
                        })
                    }
                }
            }
            Some("dependencies") => {
                manifest.dependencies.insert(key, value);
            }
            Some("sandbox") => {
                manifest.sandbox.insert(key, value);
            }
            Some(other) => {
                return Err(ManifestError {
                    line: line_number,
                    message: format!("unknown table `[{}]`", other),
                })
            }
            None => {
                return Err(ManifestError {
                    line: line_number,
                    message: "keys must live in a table".to_string(),
                })
            }
        }
    }

    Ok(manifest)
}

/// Remove a trailing `#` comment, ignoring `#` inside strings.
fn strip_comment(line: &str) -> &str {
    let bytes = line.as_bytes();
    let mut in_string = false;
    let mut quote = b'"';
    for (index, byte) in bytes.iter().enumerate() {
        match byte {
            b'"' | b'\'' if !in_string => {
                in_string = true;
                quote = *byte;
            }
            b if *b == quote && in_string => in_string = false,
            b'#' if !in_string => return &line[..index],
            _ => {}
        }
    }
    line
}

fn parse_value(text: &str, line: usize) -> Result<Value, ManifestError> {
    if text.is_empty() {
        return Err(ManifestError {
            line,
            message: "missing value".to_string(),
        });
    }

    if let Some(rest) = text.strip_prefix('"') {
        let (value, remainder) = read_string(rest, line)?;
        if !remainder.trim().is_empty() {
            return Err(ManifestError {
                line,
                message: "unexpected characters after a string value".to_string(),
            });
        }
        return Ok(Value::Str(value));
    }

    if let Some(rest) = text.strip_prefix('\'') {
        let end = rest.find('\'').ok_or(ManifestError {
            line,
            message: "unterminated literal string".to_string(),
        })?;
        return Ok(Value::Str(rest[..end].to_string()));
    }

    if let Some(rest) = text.strip_prefix('[') {
        let end = rest.find(']').ok_or(ManifestError {
            line,
            message: "unterminated array".to_string(),
        })?;
        let mut items = Vec::new();
        for part in rest[..end].split(',') {
            let part = part.trim();
            if part.is_empty() {
                continue;
            }
            items.push(parse_value(part, line)?);
        }
        return Ok(Value::Array(items));
    }

    if let Some(rest) = text.strip_prefix('{') {
        let end = rest.find('}').ok_or(ManifestError {
            line,
            message: "unterminated inline table".to_string(),
        })?;
        let mut table = BTreeMap::new();
        for part in rest[..end].split(',') {
            let part = part.trim();
            if part.is_empty() {
                continue;
            }
            let (key, value) = part.split_once('=').ok_or(ManifestError {
                line,
                message: format!("expected `key = value` in inline table, found `{}`", part),
            })?;
            table.insert(
                key.trim().to_string(),
                parse_value(value.trim(), line)?,
            );
        }
        return Ok(Value::Table(table));
    }

    match text {
        "true" => return Ok(Value::Bool(true)),
        "false" => return Ok(Value::Bool(false)),
        _ => {}
    }
    if let Ok(number) = text.parse::<i64>() {
        return Ok(Value::Int(number));
    }
    if let Ok(number) = text.parse::<f64>() {
        return Ok(Value::Float(number));
    }

    Err(ManifestError {
        line,
        message: format!("unsupported value `{}`", text),
    })
}

fn read_string(rest: &str, line: usize) -> Result<(String, &str), ManifestError> {
    let mut value = String::new();
    let mut chars = rest.char_indices();
    while let Some((index, ch)) = chars.next() {
        match ch {
            '\\' => {
                let Some((_, escape)) = chars.next() else {
                    return Err(ManifestError {
                        line,
                        message: "unterminated escape in string".to_string(),
                    });
                };
                match escape {
                    'n' => value.push('\n'),
                    't' => value.push('\t'),
                    'r' => value.push('\r'),
                    '"' => value.push('"'),
                    '\\' => value.push('\\'),
                    other => {
                        return Err(ManifestError {
                            line,
                            message: format!("unknown escape `\\{}` in string", other),
                        })
                    }
                }
            }
            '"' => return Ok((value, &rest[index + 1..])),
            other => value.push(other),
        }
    }
    Err(ManifestError {
        line,
        message: "unterminated string".to_string(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_a_minimal_manifest() {
        let manifest = parse(
            r#"
# a comment
[package]
name = "demo"
version = "0.1.0"
entry = "app.main"

[dependencies]
core = "0.2.0"

[sandbox]
default = "deny"
"#,
        )
        .expect("manifest parses");

        let package = manifest.package.clone().expect("package table");
        assert_eq!(package.name, "demo");
        assert_eq!(package.version.as_deref(), Some("0.1.0"));
        assert_eq!(manifest.entry_unit(), Some("app.main"));
        assert_eq!(
            manifest.dependencies.get("core"),
            Some(&Value::Str("0.2.0".to_string()))
        );
        assert_eq!(
            manifest.sandbox.get("default"),
            Some(&Value::Str("deny".to_string()))
        );
    }

    #[test]
    fn parses_inline_table_dependencies() {
        let manifest = parse(
            "[package]\nname = \"x\"\n\n[dependencies]\nhelpers = { path = \"../helpers\" }\n",
        )
        .expect("manifest parses");
        let dependency = manifest.dependencies.get("helpers").expect("dependency");
        let table = dependency.as_table().expect("inline table");
        assert_eq!(
            table.get("path"),
            Some(&Value::Str("../helpers".to_string()))
        );
    }

    #[test]
    fn rejects_broken_manifests() {
        assert!(parse("[package\nname = \"x\"\n").is_err());
        assert!(parse("name = \"x\"\n").is_err());
        assert!(parse("[package]\nname\n").is_err());
        assert!(parse("[package]\nname = \"unterminated\n").is_err());
        assert!(parse("[nope]\nname = \"x\"\n").is_err());
    }

    #[test]
    fn hash_inside_a_string_is_not_a_comment() {
        let manifest = parse("[package]\nname = \"a#b\"\n").expect("manifest parses");
        assert_eq!(manifest.package.unwrap().name, "a#b");
    }
}
