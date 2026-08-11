use anyhow::{Context, Result};
use sha2::{Digest, Sha256};
use std::fs;
use std::path::{Path, PathBuf};
use uuid::Uuid;

#[derive(Debug, Clone, PartialEq)]
pub struct StoredFileResult {
    pub file_id: String,
    pub original_name: String,
    pub stored_path: PathBuf,
    pub sha256: String,
    pub size_bytes: u64,
}

#[derive(Debug, Clone)]
pub struct FileStorageService {
    originals_dir: PathBuf,
}

impl FileStorageService {
    pub fn new<P: AsRef<Path>>(originals_dir: P) -> Self {
        Self {
            originals_dir: originals_dir.as_ref().to_path_buf(),
        }
    }

    pub fn originals_dir(&self) -> &Path {
        &self.originals_dir
    }

    pub fn compute_sha256<P: AsRef<Path>>(path: P) -> Result<String> {
        let bytes = fs::read(path.as_ref())
            .with_context(|| format!("Failed to read file for hashing: {}", path.as_ref().display()))?;
        let mut hasher = Sha256::new();
        hasher.update(&bytes);
        Ok(format!("{:x}", hasher.finalize()))
    }

    pub fn store_original<P: AsRef<Path>>(&self, src_path: P) -> Result<StoredFileResult> {
        let src_path = src_path.as_ref();
        if !src_path.exists() {
            anyhow::bail!("Source file does not exist: {}", src_path.display());
        }

        let original_name = src_path
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_else(|| "unknown_file".to_string());

        let extension = src_path
            .extension()
            .map(|ext| format!(".{}", ext.to_string_lossy()))
            .unwrap_or_default();

        let sha256 = Self::compute_sha256(src_path)?;
        let metadata = fs::metadata(src_path)?;
        let size_bytes = metadata.len();

        let file_id = Uuid::new_v4().to_string();

        let prefix = &sha256[..2];
        let target_dir = self.originals_dir.join(prefix);
        fs::create_dir_all(&target_dir)
            .with_context(|| format!("Failed to create storage directory: {}", target_dir.display()))?;

        let stored_filename = format!("{}{}", file_id, extension);
        let stored_path = target_dir.join(&stored_filename);

        if stored_path.exists() {
            anyhow::bail!("Destination path already exists: {}", stored_path.display());
        }

        fs::copy(src_path, &stored_path)
            .with_context(|| format!("Failed to copy file to originals storage: {}", stored_path.display()))?;

        Ok(StoredFileResult {
            file_id,
            original_name,
            stored_path,
            sha256,
            size_bytes,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn test_store_original_file() {
        let dir = tempdir().unwrap();
        let src_dir = dir.path().join("src");
        let originals_dir = dir.path().join("originals");
        fs::create_dir_all(&src_dir).unwrap();

        let src_file = src_dir.join("test_family_doc.txt");
        fs::write(&src_file, "Family memory content for testing storage").unwrap();

        let storage = FileStorageService::new(&originals_dir);
        let res = storage.store_original(&src_file).expect("Failed to store original file");

        assert_eq!(res.original_name, "test_family_doc.txt");
        assert!(res.stored_path.exists());
        assert_eq!(fs::read_to_string(&res.stored_path).unwrap(), "Family memory content for testing storage");
        assert!(!res.sha256.is_empty());
        assert_eq!(res.size_bytes, "Family memory content for testing storage".len() as u64);
    }
}
