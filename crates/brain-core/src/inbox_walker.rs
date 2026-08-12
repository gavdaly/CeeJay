use anyhow::{Context, Result};
use std::path::{Path, PathBuf};

fn is_hidden(path: &Path) -> bool {
    path.file_name()
        .and_then(|name| name.to_str())
        .is_some_and(|name| name.starts_with('.'))
}

const TEMP_EXTENSIONS: [&str; 8] = [
    "tmp",
    "temp",
    "swp",
    "swo",
    "part",
    "crdownload",
    "bak",
    "orig",
];

fn is_temp_file(path: &Path) -> bool {
    let Some(name) = path.file_name().and_then(|name| name.to_str()) else {
        return false;
    };
    let name_lower = name.to_lowercase();
    if name_lower.ends_with('~') || name_lower.starts_with('~') || name_lower == ".ds_store" {
        return true;
    }
    path.extension()
        .and_then(|ext| ext.to_str())
        .is_some_and(|ext| {
            TEMP_EXTENSIONS
                .iter()
                .any(|temp_ext| ext.eq_ignore_ascii_case(temp_ext))
        })
}

/// Recursively list candidate files under `root`, skipping hidden files and
/// temp/backup files. Returns paths sorted lexicographically.
///
/// # Errors
///
/// Returns an error if the root directory does not exist or a directory entry
/// cannot be read.
pub fn walk_inbox(root: &Path) -> Result<Vec<PathBuf>> {
    if !root.exists() {
        anyhow::bail!("Inbox directory does not exist: {}", root.display());
    }

    let mut files = Vec::new();
    let walker = walkdir::WalkDir::new(root)
        .follow_links(false)
        .into_iter()
        .filter_entry(|entry| entry.depth() == 0 || !is_hidden(entry.path()));

    for entry in walker {
        let entry = entry
            .with_context(|| format!("Failed to read directory entry under {}", root.display()))?;
        let path = entry.path();
        if entry.file_type().is_file() && !is_temp_file(path) {
            files.push(path.to_path_buf());
        }
    }

    files.sort();
    Ok(files)
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    fn write(dir: &Path, name: &str, contents: &str) {
        std::fs::write(dir.join(name), contents).unwrap();
    }
    #[test]
    fn test_walk_inbox_lists_files_recursively() {
        let dir = tempdir().unwrap();
        std::fs::create_dir_all(dir.path().join("sub")).unwrap();
        write(dir.path(), "a.txt", "a");
        write(dir.path(), "b.txt", "b");
        write(&dir.path().join("sub"), "c.txt", "c");

        let files = walk_inbox(dir.path()).unwrap();
        let names: Vec<String> = files
            .iter()
            .map(|p| p.file_name().unwrap().to_string_lossy().to_string())
            .collect();
        assert_eq!(names, vec!["a.txt", "b.txt", "c.txt"]);
    }

    #[test]
    fn test_walk_inbox_ignores_hidden_and_temp_files() {
        let dir = tempdir().unwrap();
        write(dir.path(), "letter.txt", "x");
        write(dir.path(), ".hidden.txt", "x");
        write(dir.path(), ".gitkeep", "");
        write(dir.path(), "photo.jpg~", "x");
        write(dir.path(), "notes.txt.tmp", "x");
        write(dir.path(), "report.txt.part", "x");
        write(dir.path(), "~draft.txt", "x");
        write(dir.path(), ".DS_Store", "");

        let files = walk_inbox(dir.path()).unwrap();
        let names: Vec<String> = files
            .iter()
            .map(|p| p.file_name().unwrap().to_string_lossy().to_string())
            .collect();
        assert_eq!(names, vec!["letter.txt"]);
    }

    #[test]
    fn test_walk_inbox_skips_hidden_directories() {
        let dir = tempdir().unwrap();
        std::fs::create_dir_all(dir.path().join(".trash")).unwrap();
        write(dir.path(), "ok.txt", "x");
        write(&dir.path().join(".trash"), "secret.txt", "x");

        let files = walk_inbox(dir.path()).unwrap();
        assert_eq!(files.len(), 1);
        assert_eq!(files[0].file_name().unwrap().to_string_lossy(), "ok.txt");
    }

    #[test]
    fn test_walk_inbox_missing_dir_errors() {
        let dir = tempdir().unwrap();
        let result = walk_inbox(&dir.path().join("nope"));
        assert!(result.is_err());
    }
}
