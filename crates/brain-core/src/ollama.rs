use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::time::Duration;

#[derive(Debug, Clone)]
pub struct OllamaClient {
    base_url: String,
    client: reqwest::Client,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct OllamaVersionResponse {
    pub version: String,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct OllamaModelItem {
    pub name: String,
    pub modified_at: Option<String>,
    pub size: Option<u64>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct OllamaTagsResponse {
    pub models: Vec<OllamaModelItem>,
}

impl OllamaClient {
    pub fn new(base_url: impl Into<String>, timeout_secs: u64) -> Self {
        let client = reqwest::Client::builder()
            .timeout(Duration::from_secs(timeout_secs))
            .build()
            .unwrap_or_else(|_| reqwest::Client::new());

        Self {
            base_url: base_url.into().trim_end_matches('/').to_string(),
            client,
        }
    }

    pub fn base_url(&self) -> &str {
        &self.base_url
    }

    pub async fn ping(&self) -> Result<String> {
        let url = format!("{}/api/version", self.base_url);
        let resp = self
            .client
            .get(&url)
            .send()
            .await
            .with_context(|| format!("Failed to connect to Ollama server at {}", url))?;

        if !resp.status().is_success() {
            anyhow::bail!("Ollama server returned status code: {}", resp.status());
        }

        let ver: OllamaVersionResponse = resp
            .json()
            .await
            .context("Failed to parse version JSON response from Ollama")?;

        Ok(ver.version)
    }

    pub async fn list_models(&self) -> Result<Vec<String>> {
        let url = format!("{}/api/tags", self.base_url);
        let resp = self
            .client
            .get(&url)
            .send()
            .await
            .with_context(|| format!("Failed to fetch models from Ollama tags endpoint at {}", url))?;

        if !resp.status().is_success() {
            anyhow::bail!("Ollama tags endpoint returned status: {}", resp.status());
        }

        let tags: OllamaTagsResponse = resp
            .json()
            .await
            .context("Failed to parse model tags JSON response from Ollama")?;

        Ok(tags.models.into_iter().map(|m| m.name).collect())
    }
}
