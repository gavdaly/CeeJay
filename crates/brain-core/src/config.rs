use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct AppConfig {
    pub name: String,
    pub host: String,
    pub port: u16,
    pub env: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ModelsConfig {
    pub chat_model: String,
    pub fallback_chat_model: String,
    pub vision_model: String,
    pub fallback_vision_model: String,
    pub embedding_model: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct OllamaConfig {
    pub base_url: String,
    pub timeout_seconds: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct VectorConfig {
    pub provider: String,
    pub dimension: usize,
    pub collection: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct StorageConfig {
    pub data_dir: PathBuf,
    pub inbox_dir: PathBuf,
    pub originals_dir: PathBuf,
    pub thumbnails_dir: PathBuf,
    pub receipts_dir: PathBuf,
    pub db_path: PathBuf,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct AccountingConfig {
    pub firefly_url: String,
    pub token_env_var: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct IngestionConfig {
    pub max_file_size_mb: u64,
    pub chunk_size_chars: usize,
    pub chunk_overlap_chars: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Config {
    pub app: AppConfig,
    pub models: ModelsConfig,
    pub ollama: OllamaConfig,
    pub vector: VectorConfig,
    pub storage: StorageConfig,
    pub accounting: AccountingConfig,
    pub ingestion: IngestionConfig,
}

impl Config {
    /// Load configuration from a TOML file at `path`, then apply environment
    /// variable overrides.
    ///
    /// # Errors
    ///
    /// Returns an error if the file cannot be read, is not valid TOML, or an
    /// environment override fails to parse.
    pub fn load_from_file<P: AsRef<Path>>(path: P) -> Result<Self> {
        let path = path.as_ref();
        let content = fs::read_to_string(path).with_context(|| {
            format!(
                "Failed to read configuration file at path: {}",
                path.display()
            )
        })?;
        let mut config: Config = toml::from_str(&content).with_context(|| {
            format!(
                "Failed to parse configuration TOML file at path: {}",
                path.display()
            )
        })?;
        config.apply_env_overrides()?;
        Ok(config)
    }

    fn apply_env_overrides(&mut self) -> Result<()> {
        if let Ok(host) = std::env::var("APP_HOST") {
            self.app.host = host;
        }
        if let Ok(port) = std::env::var("APP_PORT") {
            self.app.port = port
                .parse()
                .with_context(|| format!("Invalid APP_PORT: {port}"))?;
        }
        if let Ok(env) = std::env::var("APP_ENV") {
            self.app.env = env;
        }
        if let Ok(url) = std::env::var("OLLAMA_BASE_URL") {
            self.ollama.base_url = url;
        }
        if let Ok(url) = std::env::var("FIREFLY_URL") {
            self.accounting.firefly_url = url;
        }
        Ok(())
    }

    /// Load configuration from `config/default.toml` (or the workspace-relative
    /// path when run from a subdirectory).
    ///
    /// # Errors
    ///
    /// Returns an error if no default configuration file can be found or if it
    /// fails to load.
    pub fn load_default() -> Result<Self> {
        let default_path = Path::new("config/default.toml");
        if default_path.exists() {
            Self::load_from_file(default_path)
        } else {
            let parent_path = Path::new("../../config/default.toml");
            if parent_path.exists() {
                Self::load_from_file(parent_path)
            } else {
                anyhow::bail!("Configuration file default.toml not found at config/default.toml or ../../config/default.toml")
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_load_default_config() {
        let config = Config::load_default().expect("Failed to load default config in test");
        assert_eq!(config.app.name, "Family Brain");
        assert_eq!(config.models.chat_model, "gemma4");
        assert_eq!(config.models.vision_model, "moondream");
        assert_eq!(config.models.embedding_model, "nomic-embed-text");
    }

    #[test]
    fn test_env_overrides() {
        let previous = std::env::var("APP_HOST").ok();
        std::env::set_var("APP_HOST", "0.0.0.0");
        let config = Config::load_default().expect("Failed to load default config in test");
        assert_eq!(config.app.host, "0.0.0.0");
        match previous {
            Some(value) => std::env::set_var("APP_HOST", value),
            None => std::env::remove_var("APP_HOST"),
        }
    }
}
