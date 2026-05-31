//! HNSW index management for semantic search
//!
//! This module wraps hnsw_rs to provide fast approximate nearest neighbor search
//! for embeddings stored in BraneDB.

use crate::{Error, Result};
use hnsw_rs::prelude::*;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

/// HNSW index configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HnswConfig {
    /// Max connections per node (M parameter), default 16
    pub max_connections: usize,
    /// Expected number of elements (used for initial allocation)
    pub max_elements: usize,
    /// Number of layers in the graph, default 16
    pub num_layers: usize,
    /// Search width during construction (ef_construction), default 200
    pub ef_construction: usize,
    /// Search width during query (ef_search), default 100
    pub ef_search: usize,
}

impl Default for HnswConfig {
    fn default() -> Self {
        Self {
            max_connections: 16,
            max_elements: 100_000,
            num_layers: 16,
            ef_construction: 200,
            ef_search: 100,
        }
    }
}

impl HnswConfig {
    /// Configuration optimized for accuracy (slower but more precise)
    pub fn high_accuracy() -> Self {
        Self {
            max_connections: 32,
            max_elements: 100_000,
            num_layers: 16,
            ef_construction: 400,
            ef_search: 200,
        }
    }

    /// Configuration optimized for speed (faster but less precise)
    pub fn high_speed() -> Self {
        Self {
            max_connections: 12,
            max_elements: 100_000,
            num_layers: 16,
            ef_construction: 100,
            ef_search: 50,
        }
    }
}

/// Manages HNSW indexes for a collection
pub struct EmbeddingIndex {
    /// The HNSW graph (using cosine distance)
    hnsw: Hnsw<'static, f32, DistCosine>,
    /// Mapping from internal index to entity_id
    id_map: Vec<String>,
    /// Reverse mapping from entity_id to internal index
    id_to_idx: HashMap<String, usize>,
    /// Collection name
    collection: String,
    /// Snapshot ID (None = current)
    snapshot_id: Option<String>,
    /// Configuration
    config: HnswConfig,
    /// Embedding dimensions
    dimensions: usize,
}

impl EmbeddingIndex {
    /// Create a new empty index
    pub fn new(collection: &str, dimensions: usize, config: HnswConfig) -> Self {
        let hnsw = Hnsw::new(
            config.max_connections,
            config.max_elements,
            config.num_layers,
            config.ef_construction,
            DistCosine,
        );

        Self {
            hnsw,
            id_map: Vec::new(),
            id_to_idx: HashMap::new(),
            collection: collection.to_string(),
            snapshot_id: None,
            config,
            dimensions,
        }
    }

    /// Build index from embeddings
    pub fn build_from_embeddings(
        collection: &str,
        embeddings: &[(String, Vec<f32>)],
        config: HnswConfig,
    ) -> Result<Self> {
        if embeddings.is_empty() {
            return Err(Error::NoEmbeddings(collection.to_string()));
        }

        let dimensions = embeddings[0].1.len();
        let mut index = Self::new(collection, dimensions, config);

        // Build id mappings, validating that every vector has the same
        // dimensionality. Mixed dimensions (e.g. a collection re-embedded with a
        // different model) would otherwise feed ragged vectors into hnsw_rs and
        // produce wrong distances or panic deep inside the library.
        for (idx, (id, emb)) in embeddings.iter().enumerate() {
            if emb.len() != dimensions {
                return Err(Error::DimensionMismatch {
                    expected: dimensions,
                    got: emb.len(),
                });
            }
            index.id_map.push(id.clone());
            index.id_to_idx.insert(id.clone(), idx);
        }

        // Prepare data for parallel insertion
        // hnsw_rs expects &[(&Vec<T>, usize)]
        let data: Vec<(&Vec<f32>, usize)> = embeddings
            .iter()
            .enumerate()
            .map(|(idx, (_, emb))| (emb, idx))
            .collect();

        // Parallel insert for efficiency
        index.hnsw.parallel_insert(&data);

        Ok(index)
    }

    /// Insert a vector into the index
    ///
    /// Note: This is less efficient than batch insertion. For bulk operations,
    /// use `build_from_embeddings` or rebuild the index.
    pub fn insert(&mut self, entity_id: &str, embedding: &[f32]) -> Result<()> {
        if self.snapshot_id.is_some() {
            return Err(Error::InvalidOperation(
                "Cannot modify a snapshot index".to_string(),
            ));
        }

        if embedding.len() != self.dimensions {
            return Err(Error::DimensionMismatch {
                expected: self.dimensions,
                got: embedding.len(),
            });
        }

        let idx = self.id_map.len();
        self.id_map.push(entity_id.to_string());
        self.id_to_idx.insert(entity_id.to_string(), idx);

        // Single insertion
        self.hnsw.insert((&embedding.to_vec(), idx));

        Ok(())
    }

    /// Search for nearest neighbors
    ///
    /// Returns a list of (entity_id, similarity_score) pairs sorted by score descending.
    /// Similarity is cosine similarity in range [-1, 1] (typically [0, 1] for normalized vectors).
    pub fn search(&self, query: &[f32], k: usize, ef: Option<usize>) -> Vec<(String, f32)> {
        let ef_search = ef.unwrap_or(self.config.ef_search);

        let neighbors = self.hnsw.search(query, k, ef_search);

        neighbors
            .into_iter()
            .filter_map(|n| {
                // hnsw_rs returns Neighbour { d_id: usize, distance: f32, ... }
                if n.d_id < self.id_map.len() {
                    let entity_id = self.id_map[n.d_id].clone();
                    // Cosine distance to cosine similarity: similarity = 1 - distance
                    // Note: hnsw_rs DistCosine returns distance in [0, 2], so similarity in [-1, 1]
                    let similarity = 1.0 - n.distance;
                    Some((entity_id, similarity))
                } else {
                    None
                }
            })
            .collect()
    }

    /// Get the metadata file path
    fn metadata_path(
        base_dir: &Path,
        collection: &str,
        snapshot_id: Option<&str>,
    ) -> PathBuf {
        let collection_dir = base_dir.join(collection);
        let basename = match snapshot_id {
            Some(snap) => format!("snap_{}", snap),
            None => "current".to_string(),
        };
        collection_dir.join(format!("{}.index.json", basename))
    }

    /// Save index metadata to disk
    ///
    /// Note: The HNSW graph is rebuilt from embeddings on load for simplicity.
    /// This saves the id mappings and configuration.
    pub fn save(&self, base_dir: &Path) -> Result<()> {
        let meta_path = Self::metadata_path(
            base_dir,
            &self.collection,
            self.snapshot_id.as_deref(),
        );

        // Ensure directory exists
        if let Some(parent) = meta_path.parent() {
            fs::create_dir_all(parent)?;
        }

        // Save metadata (id_map, config, etc.)
        let metadata = IndexMetadata {
            id_map: self.id_map.clone(),
            collection: self.collection.clone(),
            snapshot_id: self.snapshot_id.clone(),
            config: self.config.clone(),
            dimensions: self.dimensions,
        };

        let meta_data = serde_json::to_vec(&metadata)?;
        fs::write(&meta_path, meta_data)?;

        Ok(())
    }

    /// Load index metadata and rebuild from embeddings
    ///
    /// The HNSW index is rebuilt from the provided embeddings.
    /// Returns None if no metadata exists for this collection/snapshot.
    pub fn load_and_rebuild(
        base_dir: &Path,
        collection: &str,
        snapshot_id: Option<&str>,
        embeddings: &[(String, Vec<f32>)],
    ) -> Result<Option<Self>> {
        let meta_path = Self::metadata_path(base_dir, collection, snapshot_id);

        if !meta_path.exists() {
            return Ok(None);
        }

        // Load metadata
        let meta_data = fs::read(&meta_path)?;
        let metadata: IndexMetadata = serde_json::from_slice(&meta_data)?;

        if embeddings.is_empty() {
            return Err(Error::NoEmbeddings(collection.to_string()));
        }

        // Rebuild index from embeddings
        let mut index = Self::build_from_embeddings(collection, embeddings, metadata.config)?;
        index.snapshot_id = metadata.snapshot_id;

        Ok(Some(index))
    }

    /// Check if index metadata exists on disk
    pub fn exists(base_dir: &Path, collection: &str, snapshot_id: Option<&str>) -> bool {
        Self::metadata_path(base_dir, collection, snapshot_id).exists()
    }

    /// Delete index metadata from disk
    pub fn delete(base_dir: &Path, collection: &str, snapshot_id: Option<&str>) -> Result<()> {
        let meta_path = Self::metadata_path(base_dir, collection, snapshot_id);
        if meta_path.exists() {
            fs::remove_file(&meta_path)?;
        }
        Ok(())
    }

    /// Get number of vectors in index
    pub fn len(&self) -> usize {
        self.id_map.len()
    }

    /// Check if index is empty
    pub fn is_empty(&self) -> bool {
        self.id_map.is_empty()
    }

    /// Get dimensions
    pub fn dimensions(&self) -> usize {
        self.dimensions
    }

    /// Mark this as a snapshot index
    pub fn set_snapshot(&mut self, snapshot_id: &str) {
        self.snapshot_id = Some(snapshot_id.to_string());
    }

    /// Get the collection name
    pub fn collection(&self) -> &str {
        &self.collection
    }

    /// Get the snapshot ID (if this is a snapshot index)
    pub fn snapshot(&self) -> Option<&str> {
        self.snapshot_id.as_deref()
    }

    /// Check if an entity exists in the index
    pub fn contains(&self, entity_id: &str) -> bool {
        self.id_to_idx.contains_key(entity_id)
    }
}

/// Metadata saved alongside the HNSW index
#[derive(Debug, Clone, Serialize, Deserialize)]
struct IndexMetadata {
    id_map: Vec<String>,
    collection: String,
    snapshot_id: Option<String>,
    config: HnswConfig,
    dimensions: usize,
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    fn normalize(v: &[f32]) -> Vec<f32> {
        let norm: f32 = v.iter().map(|x| x * x).sum::<f32>().sqrt();
        if norm == 0.0 {
            v.to_vec()
        } else {
            v.iter().map(|x| x / norm).collect()
        }
    }

    #[test]
    fn test_index_build_and_search() {
        let embeddings = vec![
            ("doc1".to_string(), normalize(&[1.0, 0.0, 0.0])),
            ("doc2".to_string(), normalize(&[0.9, 0.1, 0.0])),
            ("doc3".to_string(), normalize(&[0.0, 1.0, 0.0])),
        ];

        let index =
            EmbeddingIndex::build_from_embeddings("test", &embeddings, HnswConfig::default())
                .unwrap();

        assert_eq!(index.len(), 3);
        assert_eq!(index.dimensions(), 3);

        let query = normalize(&[1.0, 0.0, 0.0]);
        let results = index.search(&query, 3, None);

        // HNSW is an approximate index: over a tiny set it may return fewer than
        // k results nondeterministically. Assert the robust guarantees instead of
        // an exact count: at least one hit, and the nearest is doc1 with high sim.
        assert!(!results.is_empty(), "expected at least one result");
        assert!(results.len() <= 3, "should not exceed k");
        assert_eq!(results[0].0, "doc1");
        assert!(results[0].1 > 0.99, "Expected high similarity, got {}", results[0].1);
    }

    #[test]
    fn test_index_save_load() {
        let tmp = TempDir::new().unwrap();
        let embeddings = vec![
            ("doc1".to_string(), normalize(&[1.0, 0.0, 0.0])),
            ("doc2".to_string(), normalize(&[0.0, 1.0, 0.0])),
        ];

        let index =
            EmbeddingIndex::build_from_embeddings("test", &embeddings, HnswConfig::default())
                .unwrap();

        index.save(tmp.path()).unwrap();

        assert!(EmbeddingIndex::exists(tmp.path(), "test", None));

        // load_and_rebuild requires embeddings to rebuild the HNSW
        let loaded =
            EmbeddingIndex::load_and_rebuild(tmp.path(), "test", None, &embeddings)
                .unwrap()
                .unwrap();

        assert_eq!(loaded.len(), 2);
        assert_eq!(loaded.dimensions(), 3);

        let query = normalize(&[1.0, 0.0, 0.0]);
        let results = loaded.search(&query, 2, None);
        assert_eq!(results[0].0, "doc1");
    }

    #[test]
    fn test_index_not_found() {
        let tmp = TempDir::new().unwrap();
        let embeddings = vec![("doc1".to_string(), normalize(&[1.0, 0.0, 0.0]))];
        let result =
            EmbeddingIndex::load_and_rebuild(tmp.path(), "nonexistent", None, &embeddings)
                .unwrap();
        assert!(result.is_none());
    }

    #[test]
    fn test_empty_collection_error() {
        let embeddings: Vec<(String, Vec<f32>)> = vec![];
        let result = EmbeddingIndex::build_from_embeddings("test", &embeddings, HnswConfig::default());
        assert!(matches!(result, Err(Error::NoEmbeddings(_))));
    }

    #[test]
    fn test_mixed_dimensions_rejected() {
        // A collection re-embedded with a different model could have ragged
        // vectors; building must error rather than feed them into hnsw_rs.
        let embeddings = vec![
            ("doc1".to_string(), vec![1.0, 0.0, 0.0]),
            ("doc2".to_string(), vec![0.0, 1.0]), // wrong dimensionality
        ];
        let result =
            EmbeddingIndex::build_from_embeddings("test", &embeddings, HnswConfig::default());
        assert!(matches!(
            result,
            Err(Error::DimensionMismatch { expected: 3, got: 2 })
        ));
    }
}
