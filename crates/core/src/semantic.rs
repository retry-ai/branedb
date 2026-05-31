//! Semantic search module - embedding storage and similarity search

use crate::storage::Storage;
use crate::{Document, Result};
use rusqlite::params;
use serde::{Deserialize, Serialize};

/// Options for semantic search
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct SemanticSearchOptions {
    /// Maximum number of results to return (default: 10)
    pub limit: usize,
    /// Minimum similarity score threshold (0.0 - 1.0)
    pub min_score: Option<f32>,
    /// Whether to include full document data in results
    pub include_document: bool,
    /// HNSW ef_search parameter (higher = more accurate but slower)
    pub ef_search: Option<usize>,
}

/// A hit from semantic search
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SemanticHit {
    /// Entity ID
    pub id: String,
    /// Cosine similarity score (0.0 - 1.0)
    pub score: f32,
    /// Full document data (if include_document was true)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub document: Option<Document>,
}

/// Result of semantic search
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SemanticSearchResult {
    /// Total number of matches found
    pub found: usize,
    /// The hits (limited by options.limit)
    pub hits: Vec<SemanticHit>,
    /// Search time in milliseconds
    pub search_time_ms: u64,
}

// === Byte Conversion Helpers ===

/// Convert f32 embedding to bytes (little-endian)
pub fn embedding_to_bytes(embedding: &[f32]) -> Vec<u8> {
    embedding.iter().flat_map(|f| f.to_le_bytes()).collect()
}

/// Convert bytes back to f32 embedding
pub fn bytes_to_embedding(bytes: &[u8]) -> Vec<f32> {
    bytes
        .chunks_exact(4)
        .map(|chunk| f32::from_le_bytes(chunk.try_into().unwrap()))
        .collect()
}

impl Storage {
    /// Store an embedding for an entity
    pub fn store_embedding(
        &self,
        collection: &str,
        entity_id: &str,
        embedding: &[f32],
        model_name: Option<&str>,
    ) -> Result<()> {
        let embedding_bytes = embedding_to_bytes(embedding);
        let dimensions = embedding.len() as i32;
        let now = chrono::Utc::now().timestamp();

        self.conn().execute(
            r#"
            INSERT INTO _embeddings (collection, entity_id, embedding, dimensions, model_name, created_at, updated_at)
            VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?6)
            ON CONFLICT(collection, entity_id) DO UPDATE SET
                embedding = excluded.embedding,
                dimensions = excluded.dimensions,
                model_name = excluded.model_name,
                updated_at = excluded.updated_at
            "#,
            params![collection, entity_id, embedding_bytes, dimensions, model_name, now],
        )?;

        // The cached HNSW index for this collection is now stale.
        self.invalidate_semantic_index(collection);

        Ok(())
    }

    /// Store multiple embeddings in a batch
    pub fn store_embeddings_batch(
        &self,
        collection: &str,
        embeddings: &[(&str, &[f32])], // (entity_id, embedding)
        model_name: Option<&str>,
    ) -> Result<usize> {
        let now = chrono::Utc::now().timestamp();
        let mut count = 0;

        for (entity_id, embedding) in embeddings {
            let embedding_bytes = embedding_to_bytes(embedding);
            let dimensions = embedding.len() as i32;

            self.conn().execute(
                r#"
                INSERT INTO _embeddings (collection, entity_id, embedding, dimensions, model_name, created_at, updated_at)
                VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?6)
                ON CONFLICT(collection, entity_id) DO UPDATE SET
                    embedding = excluded.embedding,
                    dimensions = excluded.dimensions,
                    model_name = excluded.model_name,
                    updated_at = excluded.updated_at
                "#,
                params![collection, entity_id, embedding_bytes, dimensions, model_name, now],
            )?;
            count += 1;
        }

        if count > 0 {
            self.invalidate_semantic_index(collection);
        }

        Ok(count)
    }

    /// Get embedding for an entity
    pub fn get_embedding(&self, collection: &str, entity_id: &str) -> Result<Option<Vec<f32>>> {
        let result = self.conn().query_row(
            "SELECT embedding FROM _embeddings WHERE collection = ?1 AND entity_id = ?2",
            params![collection, entity_id],
            |row| {
                let bytes: Vec<u8> = row.get(0)?;
                Ok(bytes_to_embedding(&bytes))
            },
        );

        match result {
            Ok(embedding) => Ok(Some(embedding)),
            Err(rusqlite::Error::QueryReturnedNoRows) => Ok(None),
            Err(e) => Err(e.into()),
        }
    }

    /// Delete embedding for an entity
    pub fn delete_embedding(&self, collection: &str, entity_id: &str) -> Result<bool> {
        let rows = self.conn().execute(
            "DELETE FROM _embeddings WHERE collection = ?1 AND entity_id = ?2",
            params![collection, entity_id],
        )?;
        if rows > 0 {
            self.invalidate_semantic_index(collection);
        }
        Ok(rows > 0)
    }

    /// Get all embeddings for a collection
    pub fn get_all_embeddings(&self, collection: &str) -> Result<Vec<(String, Vec<f32>)>> {
        let mut stmt = self
            .conn()
            .prepare("SELECT entity_id, embedding FROM _embeddings WHERE collection = ?1")?;

        let results: Vec<(String, Vec<f32>)> = stmt
            .query_map(params![collection], |row| {
                let id: String = row.get(0)?;
                let bytes: Vec<u8> = row.get(1)?;
                Ok((id, bytes_to_embedding(&bytes)))
            })?
            .filter_map(|r| r.ok())
            .collect();

        Ok(results)
    }

    /// Count embeddings in a collection
    pub fn count_embeddings(&self, collection: &str) -> Result<usize> {
        let count: i64 = self.conn().query_row(
            "SELECT COUNT(*) FROM _embeddings WHERE collection = ?1",
            params![collection],
            |row| row.get(0),
        )?;
        Ok(count as usize)
    }

    /// Store embedding state for a snapshot (used during commit_snapshot)
    pub fn store_embedding_state(
        &self,
        collection: &str,
        snapshot_id: &str,
        entity_id: &str,
        state: &str,
        embedding: Option<&[f32]>,
    ) -> Result<()> {
        let (embedding_bytes, dimensions): (Option<Vec<u8>>, Option<i32>) = match embedding {
            Some(e) => (Some(embedding_to_bytes(e)), Some(e.len() as i32)),
            None => (None, None),
        };

        self.conn().execute(
            r#"
            INSERT INTO _embedding_states (collection, snapshot_id, entity_id, state, embedding, dimensions)
            VALUES (?1, ?2, ?3, ?4, ?5, ?6)
            ON CONFLICT(collection, snapshot_id, entity_id) DO UPDATE SET
                state = excluded.state,
                embedding = excluded.embedding,
                dimensions = excluded.dimensions
            "#,
            params![
                collection,
                snapshot_id,
                entity_id,
                state,
                embedding_bytes,
                dimensions
            ],
        )?;

        Ok(())
    }

    /// Copy all current embeddings to a snapshot state
    pub fn snapshot_embeddings(&self, collection: &str, snapshot_id: &str) -> Result<usize> {
        let rows = self.conn().execute(
            r#"
            INSERT INTO _embedding_states (collection, snapshot_id, entity_id, state, embedding, dimensions)
            SELECT collection, ?2, entity_id, 'active', embedding, dimensions
            FROM _embeddings
            WHERE collection = ?1
            "#,
            params![collection, snapshot_id],
        )?;
        Ok(rows)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_embedding_bytes_roundtrip() {
        let original = vec![0.1, 0.2, -0.3, 0.4];
        let bytes = embedding_to_bytes(&original);
        let recovered = bytes_to_embedding(&bytes);

        assert_eq!(original.len(), recovered.len());
        for (a, b) in original.iter().zip(recovered.iter()) {
            assert!((a - b).abs() < 0.0001);
        }
    }

    #[test]
    fn test_embedding_bytes_empty() {
        let original: Vec<f32> = vec![];
        let bytes = embedding_to_bytes(&original);
        let recovered = bytes_to_embedding(&bytes);
        assert!(recovered.is_empty());
    }

    #[test]
    fn test_embedding_bytes_large() {
        // Test with typical embedding size (1536 dims for OpenAI)
        let original: Vec<f32> = (0..1536).map(|i| i as f32 / 1536.0).collect();
        let bytes = embedding_to_bytes(&original);
        let recovered = bytes_to_embedding(&bytes);

        assert_eq!(original.len(), recovered.len());
        assert_eq!(bytes.len(), 1536 * 4); // 4 bytes per f32
    }
}
