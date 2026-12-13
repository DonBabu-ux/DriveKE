//! `.tds` source discovery.
//!
//! M1 defines how `tide` finds TideScript sources: every file ending in
//! `.tds` under the project directory, skipping build output and hidden
//! directories.

use std::path::{Path, PathBuf};

/// Directories that never contain project sources.
const SKIPPED_DIRECTORIES: [&str; 4] = ["target", "node_modules", ".git", ".svn"];

/// Collect every `.tds` file under `root`, sorted for reproducibility.
pub fn discover_sources(root: &Path) -> std::io::Result<Vec<PathBuf>> {
    let mut found = Vec::new();
    walk(root, &mut found)?;
    found.sort();
    Ok(found)
}

fn walk(directory: &Path, found: &mut Vec<PathBuf>) -> std::io::Result<()> {
    let entries = match std::fs::read_dir(directory) {
        Ok(entries) => entries,
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        Err(err) => return Err(err),
    };

    for entry in entries {
        let entry = entry?;
        let path = entry.path();
        let file_name = entry.file_name();
        let file_name = file_name.to_string_lossy();

        if file_name.starts_with('.') {
            continue;
        }
        if entry.file_type()?.is_dir() {
            if SKIPPED_DIRECTORIES.contains(&file_name.as_ref()) {
                continue;
            }
            walk(&path, found)?;
        } else if path.extension().and_then(|ext| ext.to_str()) == Some("tds") {
            found.push(path);
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_sources_and_skips_build_output() {
        let root = std::env::temp_dir().join(format!(
            "tide-discover-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        std::fs::create_dir_all(root.join("src")).unwrap();
        std::fs::create_dir_all(root.join("target/debug")).unwrap();
        std::fs::write(root.join("src/main.tds"), "unit app.main;\n").unwrap();
        std::fs::write(root.join("src/notes.txt"), "not source").unwrap();
        std::fs::write(root.join("target/debug/generated.tds"), "unit generated;\n").unwrap();

        let found = discover_sources(&root).expect("discovery succeeds");
        let names: Vec<String> = found
            .iter()
            .map(|path| path.file_name().unwrap().to_string_lossy().into_owned())
            .collect();
        assert_eq!(names, vec!["main.tds".to_string()]);

        std::fs::remove_dir_all(&root).ok();
    }
}
