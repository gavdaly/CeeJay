use anyhow::Result;
use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::RwLock;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct VectorRecord {
    pub id: String,
    pub source_type: String,
    pub source_id: String,
    pub collection: String,
    pub vector: Vec<f32>,
    pub metadata_json: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct VectorMatch {
    pub record: VectorRecord,
    pub score: f32,
}

#[async_trait]
pub trait VectorStore: Send + Sync {
    async fn upsert(&self, record: VectorRecord) -> Result<()>;
    async fn search(
        &self,
        query_vector: &[f32],
        collection_filter: Option<&str>,
        top_k: usize,
    ) -> Result<Vec<VectorMatch>>;
    async fn delete_by_source(&self, source_type: &str, source_id: &str) -> Result<()>;
}

/// Fallback in-memory vector store with exact cosine similarity matching.
#[derive(Debug, Clone, Default)]
pub struct InMemoryVectorStore {
    records: Arc<RwLock<HashMap<String, VectorRecord>>>,
}

impl InMemoryVectorStore {
    #[must_use]
    pub fn new() -> Self {
        Self {
            records: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    #[must_use]
    pub fn cosine_similarity(a: &[f32], b: &[f32]) -> f32 {
        if a.len() != b.len() || a.is_empty() {
            return 0.0;
        }
        let dot: f32 = a.iter().zip(b.iter()).map(|(x, y)| x * y).sum();
        let norm_a: f32 = a.iter().map(|x| x * x).sum::<f32>().sqrt();
        let norm_b: f32 = b.iter().map(|x| x * x).sum::<f32>().sqrt();

        if norm_a == 0.0 || norm_b == 0.0 {
            0.0
        } else {
            dot / (norm_a * norm_b)
        }
    }
}

#[async_trait]
impl VectorStore for InMemoryVectorStore {
    async fn upsert(&self, record: VectorRecord) -> Result<()> {
        let mut map = self.records.write().await;
        map.insert(record.id.clone(), record);
        Ok(())
    }

    async fn search(
        &self,
        query_vector: &[f32],
        collection_filter: Option<&str>,
        top_k: usize,
    ) -> Result<Vec<VectorMatch>> {
        let map = self.records.read().await;
        let mut matches: Vec<VectorMatch> = map
            .values()
            .filter(|rec| {
                if let Some(col) = collection_filter {
                    rec.collection == col
                } else {
                    true
                }
            })
            .map(|rec| {
                let score = Self::cosine_similarity(query_vector, &rec.vector);
                VectorMatch {
                    record: rec.clone(),
                    score,
                }
            })
            .collect();

        matches.sort_by(|a, b| {
            b.score
                .partial_cmp(&a.score)
                .unwrap_or(std::cmp::Ordering::Equal)
        });
        matches.truncate(top_k);

        Ok(matches)
    }

    async fn delete_by_source(&self, source_type: &str, source_id: &str) -> Result<()> {
        let mut map = self.records.write().await;
        map.retain(|_, rec| !(rec.source_type == source_type && rec.source_id == source_id));
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_in_memory_vector_store() {
        let store = InMemoryVectorStore::new();

        let rec1 = VectorRecord {
            id: "v1".to_string(),
            source_type: "document".to_string(),
            source_id: "doc-1".to_string(),
            collection: "household_documents".to_string(),
            vector: vec![1.0, 0.0, 0.0],
            metadata_json: None,
        };

        let rec2 = VectorRecord {
            id: "v2".to_string(),
            source_type: "document".to_string(),
            source_id: "doc-2".to_string(),
            collection: "household_documents".to_string(),
            vector: vec![0.0, 1.0, 0.0],
            metadata_json: None,
        };

        store.upsert(rec1).await.unwrap();
        store.upsert(rec2).await.unwrap();

        let query = vec![0.9, 0.1, 0.0];
        let matches = store.search(&query, None, 10).await.unwrap();

        assert_eq!(matches.len(), 2);
        assert_eq!(matches[0].record.id, "v1");
        assert!(matches[0].score > matches[1].score);
    }
}
