use anyhow::{Context, Result};
use std::path::{Path, PathBuf};

fn is_hidden(path: &Path) -> bool {
    path.file_name()
        .and_then(|name| name.to_str())
        .map(|name| name.starts_with('.'))
        .unwrap_or(false)
}

fn is_temp_file(path: &Path) -> bool {
    path.file_name()
        .and_then(|name| name.to_str())
        .map(|name| {
            let lower = name.to_lowercase();
            lower.ends_with("~")
                || lower.starts_with('~')
                || lower.ends_with(".tmp")
                || lower.ends_with(".temp")
                || lower.ends_with(".swp")
                || lower.ends_with(".swo")
                || lower.ends_with(".part")
                || lower.ends_with(".crdownload")
                || lower.ends_with(".bak")
                || lower.ends_with(".orig")
                || lower.ends_with(".ds_store")
        })
        .unwrap_or(false)
}

/// Recursively list candidate files under `root`, skipping hidden files and
/// temp/backup files. Returns paths sorted lexicographically.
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
