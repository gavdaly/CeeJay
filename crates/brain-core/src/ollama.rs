use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::time::{Duration, Instant};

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

#[derive(Debug, Serialize)]
pub struct OllamaEmbeddingRequest {
    pub model: String,
    pub prompt: String,
}

#[derive(Debug, Deserialize)]
pub struct OllamaEmbeddingResponse {
    pub embedding: Vec<f32>,
}

#[derive(Debug, Serialize)]
pub struct OllamaGenerateRequest {
    pub model: String,
    pub prompt: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub images: Option<Vec<String>>,
    pub stream: bool,
}

#[derive(Debug, Deserialize)]
pub struct OllamaGenerateResponse {
    pub response: String,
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

    #[must_use]
    pub fn base_url(&self) -> &str {
        &self.base_url
    }

    /// Ping the Ollama `/api/version` endpoint and return the version string.
    ///
    /// # Errors
    ///
    /// Returns an error if the server cannot be reached, returns a non-success
    /// status, or the version payload cannot be parsed.
    pub async fn ping(&self) -> Result<String> {
        let url = format!("{}/api/version", self.base_url);
        let resp = self
            .client
            .get(&url)
            .send()
            .await
            .with_context(|| format!("Failed to connect to Ollama server at {url}"))?;

        if !resp.status().is_success() {
            anyhow::bail!("Ollama server returned status code: {}", resp.status());
        }

        let ver: OllamaVersionResponse = resp
            .json()
            .await
            .context("Failed to parse version JSON response from Ollama")?;

        Ok(ver.version)
    }

    /// List installed model names from the Ollama `/api/tags` endpoint.
    ///
    /// # Errors
    ///
    /// Returns an error if the request fails, the endpoint returns a
    /// non-success status, or the tags payload cannot be parsed.
    pub async fn list_models(&self) -> Result<Vec<String>> {
        let url = format!("{}/api/tags", self.base_url);
        let resp = self.client.get(&url).send().await.with_context(|| {
            format!("Failed to fetch models from Ollama tags endpoint at {url}")
        })?;

        if !resp.status().is_success() {
            anyhow::bail!("Ollama tags endpoint returned status: {}", resp.status());
        }

        let tags: OllamaTagsResponse = resp
            .json()
            .await
            .context("Failed to parse model tags JSON response from Ollama")?;

        Ok(tags.models.into_iter().map(|m| m.name).collect())
    }

    /// Embed `text` with `model`, returning the vector and the elapsed time.
    ///
    /// # Errors
    ///
    /// Returns an error if the request fails, the endpoint returns a
    /// non-success status, or the embedding payload cannot be parsed.
    pub async fn embed_text(&self, model: &str, text: &str) -> Result<(Vec<f32>, Duration)> {
        let url = format!("{}/api/embeddings", self.base_url);
        let req_payload = OllamaEmbeddingRequest {
            model: model.to_string(),
            prompt: text.to_string(),
        };

        let start = Instant::now();
        let resp = self
            .client
            .post(&url)
            .json(&req_payload)
            .send()
            .await
            .with_context(|| format!("Failed to request embeddings from Ollama at {url}"))?;

        if !resp.status().is_success() {
            let status = resp.status();
            let err_text = resp.text().await.unwrap_or_default();
            anyhow::bail!("Ollama embeddings API error (status {status}): {err_text}");
        }

        let res: OllamaEmbeddingResponse = resp
            .json()
            .await
            .context("Failed to parse embedding response JSON")?;

        let elapsed = start.elapsed();
        Ok((res.embedding, elapsed))
    }

    /// Generate a caption for `image_bytes` using the vision `model`, with the
    /// given prompt or a default, returning the caption and elapsed time.
    ///
    /// # Errors
    ///
    /// Returns an error if the request fails, the endpoint returns a
    /// non-success status, or the generate payload cannot be parsed.
    pub async fn caption_image(
        &self,
        model: &str,
        image_bytes: &[u8],
        custom_prompt: Option<&str>,
    ) -> Result<(String, Duration)> {
        use base64::Engine;
        let b64_image = base64::engine::general_purpose::STANDARD.encode(image_bytes);
        let prompt = custom_prompt.unwrap_or(
            "Describe what is visible in this image concisely. List main objects, colors, and scene setting. Do not guess or invent names, dates, or places not explicitly written in the image."
        );

        let url = format!("{}/api/generate", self.base_url);
        let req_payload = OllamaGenerateRequest {
            model: model.to_string(),
            prompt: prompt.to_string(),
            images: Some(vec![b64_image]),
            stream: false,
        };

        let start = Instant::now();
        let resp = self
            .client
            .post(&url)
            .json(&req_payload)
            .send()
            .await
            .with_context(|| {
                format!("Failed to request vision image captioning from Ollama at {url}")
            })?;

        if !resp.status().is_success() {
            let status = resp.status();
            let err_text = resp.text().await.unwrap_or_default();
            anyhow::bail!("Ollama vision generate API error (status {status}): {err_text}");
        }

        let res: OllamaGenerateResponse = resp
            .json()
            .await
            .context("Failed to parse vision response JSON")?;

        let elapsed = start.elapsed();
        Ok((res.response, elapsed))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_ollama_client_init() {
        let client = OllamaClient::new("http://localhost:11434/", 30);
        assert_eq!(client.base_url(), "http://localhost:11434");
    }

    #[test]
    fn test_embedding_request_serialization() {
        let req = OllamaEmbeddingRequest {
            model: "nomic-embed-text".to_string(),
            prompt: "test prompt".to_string(),
        };
        let json = serde_json::to_string(&req).expect("serialization failed");
        assert!(json.contains("nomic-embed-text"));
        assert!(json.contains("test prompt"));
    }
}
