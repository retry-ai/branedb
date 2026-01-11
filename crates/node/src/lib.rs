use branedb_core::{
    Brane as BraneCore, BraneBuilder, BulkImportOptions, CollectionSchema, CommitSnapshotOptions,
    Document, Error as BraneError, ExpandOptions, ExpandWithHistoryOptions, SearchOptions,
    StorageConfig,
};
use napi::bindgen_prelude::*;
use napi_derive::napi;

/// Convert BraneDB errors to NAPI errors with structured information
fn convert_error(e: BraneError) -> Error {
    let (code, message) = match &e {
        BraneError::RegistrationRequired(msg) => ("REGISTRATION_REQUIRED", msg.clone()),
        BraneError::LicenseValidation(msg) => ("LICENSE_VALIDATION_FAILED", msg.clone()),
        BraneError::DocumentLimitExceeded { current, max } => (
            "DOCUMENT_LIMIT_EXCEEDED",
            format!("Document limit exceeded: {}/{} documents", current, max),
        ),
        BraneError::EdgeLimitExceeded { current, max } => (
            "EDGE_LIMIT_EXCEEDED",
            format!("Edge limit exceeded: {}/{} edges", current, max),
        ),
        BraneError::EmailVerificationRequired(msg) => ("EMAIL_VERIFICATION_REQUIRED", msg.clone()),
        BraneError::LicenseExpired(msg) => ("LICENSE_EXPIRED", msg.clone()),
        BraneError::Network(msg) => ("NETWORK_ERROR", msg.clone()),
        BraneError::Validation(msg) => ("VALIDATION_ERROR", msg.clone()),
        _ => ("BRANEDB_ERROR", e.to_string()),
    };

    // Create error with code as reason prefix for easy parsing
    Error::from_reason(format!("[{}] {}", code, message))
}

#[napi]
pub struct Brane {
    inner: BraneCore,
}

#[napi]
impl Brane {
    /// Create a new BraneDB instance at the given path.
    ///
    /// For advanced configuration, use `Brane.withOptions()` instead.
    #[napi(constructor)]
    pub fn new(path: String) -> Result<Self> {
        let inner = BraneCore::open(&path).map_err(|e| Error::from_reason(e.to_string()))?;
        Ok(Self { inner })
    }

    /// Create a BraneDB instance with custom configuration options.
    ///
    /// Options:
    /// - `preset`: "memory_optimized" | "performance_optimized" | undefined
    /// - `cache_size`: Number of documents to cache (default: 10,000)
    /// - `snapshot_chain_cache_size`: Number of snapshot chains to cache (default: 1,000)
    /// - `caching_enabled`: Whether to enable caching (default: true)
    /// - `wal_mode`: Whether to enable WAL mode (default: true for file-based)
    /// - `skip_license`: Skip license validation (for testing/offline development)
    ///
    /// Example:
    /// ```js
    /// const db = Brane.withOptions("./my.db", { preset: "performance_optimized" });
    /// const db = Brane.withOptions("./my.db", { cache_size: 50000 });
    /// const db = Brane.withOptions(":memory:", { caching_enabled: false });
    /// const db = Brane.withOptions("./my.db", { skip_license: true }); // For testing
    /// ```
    #[napi(factory)]
    pub fn with_options(path: String, options: serde_json::Value) -> Result<Self> {
        let mut config = if let Some(preset) = options.get("preset").and_then(|v| v.as_str()) {
            match preset {
                "memory_optimized" => StorageConfig::memory_optimized(),
                "performance_optimized" => StorageConfig::performance_optimized(),
                _ => StorageConfig::default(),
            }
        } else {
            StorageConfig::default()
        };

        // Override individual settings if provided
        if let Some(size) = options.get("cache_size").and_then(|v| v.as_u64()) {
            config.cache.document_cache_size = size as usize;
        }
        if let Some(size) = options
            .get("snapshot_chain_cache_size")
            .and_then(|v| v.as_u64())
        {
            config.cache.snapshot_chain_cache_size = size as usize;
        }
        if let Some(enabled) = options.get("caching_enabled").and_then(|v| v.as_bool()) {
            config.cache.enabled = enabled;
        }
        if let Some(wal) = options.get("wal_mode").and_then(|v| v.as_bool()) {
            config.wal_mode = wal;
        }

        let skip_license = options
            .get("skip_license")
            .and_then(|v| v.as_bool())
            .unwrap_or(false);

        let mut builder = BraneBuilder::new().path(&path).with_config(config);

        if skip_license {
            builder = builder.skip_license();
        }

        let inner = builder.build().map_err(convert_error)?;
        Ok(Self { inner })
    }

    // ==========================================
    // Cache Management & Monitoring
    // ==========================================

    /// Get current cache statistics.
    ///
    /// Returns:
    /// - `document_cache_size`: Number of documents currently cached
    /// - `snapshot_chain_cache_size`: Number of snapshot chains cached
    /// - `enabled`: Whether caching is enabled
    #[napi]
    pub fn cache_stats(&self) -> serde_json::Value {
        let stats = self.inner.cache_stats();
        serde_json::json!({
            "document_cache_size": stats.document_cache_size,
            "snapshot_chain_cache_size": stats.snapshot_chain_cache_size,
            "enabled": stats.enabled
        })
    }

    /// Clear all caches.
    ///
    /// Forces all cached data to be reloaded from the database on next access.
    /// Useful for debugging or after bulk operations.
    #[napi]
    pub fn clear_cache(&self) {
        self.inner.clear_cache();
    }

    /// Invalidate a specific document from the cache.
    ///
    /// Use this if you know external changes have been made to a document.
    #[napi]
    pub fn invalidate_document_cache(&self, collection: String, doc_id: String) {
        self.inner.invalidate_document_cache(&collection, &doc_id);
    }

    /// Invalidate snapshot chain caches for a collection.
    ///
    /// Use this after external modifications to snapshot data.
    #[napi]
    pub fn invalidate_snapshot_chains(&self, collection: String) {
        self.inner.invalidate_snapshot_chains(&collection);
    }

    // ==========================================
    // License Management
    // ==========================================

    /// Get current license tier.
    ///
    /// Returns: "free" | "pro" | "enterprise" | "unknown"
    #[napi]
    pub fn license_tier(&self) -> String {
        self.inner.license_tier()
    }

    /// Get current license limits.
    ///
    /// Returns:
    /// - `max_documents`: Maximum documents allowed (-1 for unlimited)
    /// - `max_edges`: Maximum edges allowed (-1 for unlimited)
    #[napi]
    pub fn license_limits(&self) -> serde_json::Value {
        let limits = self.inner.license_limits();
        serde_json::json!({
            "max_documents": limits.max_documents,
            "max_edges": limits.max_edges
        })
    }

    #[napi]
    pub fn create_collection(&self, schema: serde_json::Value) -> Result<()> {
        let schema: CollectionSchema =
            serde_json::from_value(schema).map_err(|e| Error::from_reason(e.to_string()))?;
        self.inner
            .create_collection(schema)
            .map_err(|e| Error::from_reason(e.to_string()))
    }

    #[napi]
    pub fn get_collection(&self, name: String) -> Result<serde_json::Value> {
        let info = self
            .inner
            .get_collection(&name)
            .map_err(|e| Error::from_reason(e.to_string()))?;
        serde_json::to_value(&info).map_err(|e| Error::from_reason(e.to_string()))
    }

    #[napi]
    pub fn list_collections(&self) -> Result<serde_json::Value> {
        let collections = self
            .inner
            .list_collections()
            .map_err(|e| Error::from_reason(e.to_string()))?;
        serde_json::to_value(&collections).map_err(|e| Error::from_reason(e.to_string()))
    }

    #[napi]
    pub fn delete_collection(&self, name: String) -> Result<()> {
        self.inner
            .delete_collection(&name)
            .map_err(|e| Error::from_reason(e.to_string()))
    }

    // ==========================================
    // Schema Management
    // ==========================================

    /// Get the full schema for a collection including type definitions.
    ///
    /// Returns:
    /// - name: Collection name
    /// - types: Object mapping type names to type definitions
    /// - default_type: Optional default type for documents without _type
    /// - auto_extract_edges: Whether to auto-extract edges from arrays
    /// - fields: Legacy field definitions (deprecated)
    #[napi]
    pub fn get_collection_schema(&self, name: String) -> Result<serde_json::Value> {
        let schema = self
            .inner
            .get_collection_schema(&name)
            .map_err(|e| Error::from_reason(e.to_string()))?;
        serde_json::to_value(&schema).map_err(|e| Error::from_reason(e.to_string()))
    }

    /// Update a collection's schema.
    ///
    /// Pass the full schema object including type definitions.
    #[napi]
    pub fn update_collection_schema(&self, name: String, schema: serde_json::Value) -> Result<()> {
        let schema: CollectionSchema =
            serde_json::from_value(schema).map_err(|e| Error::from_reason(e.to_string()))?;
        self.inner
            .update_collection_schema(&name, &schema)
            .map_err(|e| Error::from_reason(e.to_string()))
    }

    /// Validate a document against the collection's schema.
    ///
    /// Returns:
    /// - valid: Whether the document is valid
    /// - doc_type: The detected or default type
    /// - errors: Array of validation errors (if any)
    ///
    /// Note: Validation only enforces when type has strict: true
    #[napi]
    pub fn validate_document(
        &self,
        collection: String,
        id: String,
        data: serde_json::Value,
    ) -> Result<serde_json::Value> {
        let doc = Document { id, data };
        let result = self
            .inner
            .validate_document(&collection, &doc)
            .map_err(|e| Error::from_reason(e.to_string()))?;
        serde_json::to_value(&result).map_err(|e| Error::from_reason(e.to_string()))
    }

    /// Get statistics about document types in a collection.
    ///
    /// Returns an object mapping type names to document counts.
    /// Documents without _type field are counted as "_untyped".
    #[napi]
    pub fn get_type_stats(&self, collection: String) -> Result<serde_json::Value> {
        let stats = self
            .inner
            .get_type_stats(&collection)
            .map_err(|e| Error::from_reason(e.to_string()))?;
        serde_json::to_value(&stats).map_err(|e| Error::from_reason(e.to_string()))
    }

    /// Analyze documents to suggest type definitions.
    ///
    /// Examines a sample of documents and infers field types based on values.
    /// Groups documents by their _type field.
    ///
    /// Arguments:
    /// - collection: Collection name
    /// - sample_size: Number of documents to analyze (default: 100)
    ///
    /// Returns array of suggested TypeDef objects.
    #[napi]
    pub fn analyze_types(
        &self,
        collection: String,
        sample_size: Option<u32>,
    ) -> Result<serde_json::Value> {
        let types = self
            .inner
            .analyze_types(&collection, sample_size.unwrap_or(100) as usize)
            .map_err(|e| Error::from_reason(e.to_string()))?;
        serde_json::to_value(&types).map_err(|e| Error::from_reason(e.to_string()))
    }

    /// Reindex all documents in a collection.
    ///
    /// Call this after changing schema searchable fields to rebuild the FTS index.
    /// Only fields marked as `searchable: true` in the schema will be indexed.
    ///
    /// Returns the number of documents reindexed.
    #[napi]
    pub fn reindex_collection(&self, collection: String) -> Result<u32> {
        let count = self
            .inner
            .reindex_collection(&collection)
            .map_err(|e| Error::from_reason(e.to_string()))?;
        Ok(count as u32)
    }

    // ==========================================
    // Document Operations
    // ==========================================

    #[napi]
    pub fn insert(&self, collection: String, id: String, data: serde_json::Value) -> Result<()> {
        let doc = Document { id, data };
        self.inner
            .insert_document(&collection, doc)
            .map_err(convert_error)
    }

    #[napi]
    pub fn upsert(&self, collection: String, id: String, data: serde_json::Value) -> Result<()> {
        let doc = Document { id, data };
        self.inner
            .upsert_document(&collection, doc)
            .map_err(convert_error)
    }

    /// Bulk insert documents with optimized transaction batching.
    ///
    /// Options:
    /// - batch_size: Number of documents per transaction batch (default: 1000)
    /// - continue_on_error: Whether to continue on error (default: true)
    /// - return_errors: Whether to return individual errors (default: true)
    ///
    /// Returns:
    /// - imported: Number of documents successfully imported
    /// - failed: Number of documents that failed to import
    /// - import_time_ms: Time taken in milliseconds
    /// - errors: Array of { id, error } for failed documents
    #[napi]
    pub fn bulk_insert(
        &self,
        collection: String,
        documents: Vec<serde_json::Value>,
        options: Option<serde_json::Value>,
    ) -> Result<serde_json::Value> {
        let docs: Vec<Document> = documents
            .into_iter()
            .map(|v| {
                let id = v
                    .get("id")
                    .and_then(|id| id.as_str())
                    .map(|s| s.to_string())
                    .unwrap_or_default();

                // Clone the data, removing the 'id' field since Document stores it separately
                let mut data = v.clone();
                if let Some(obj) = data.as_object_mut() {
                    obj.remove("id");
                }

                Document { id, data }
            })
            .collect();

        // Validate that all documents have IDs
        for doc in &docs {
            if doc.id.is_empty() {
                return Err(Error::from_reason("Each document must have an 'id' field"));
            }
        }

        let opts = if let Some(v) = options {
            BulkImportOptions {
                batch_size: v
                    .get("batch_size")
                    .and_then(|v| v.as_u64())
                    .map(|n| n as usize),
                continue_on_error: v
                    .get("continue_on_error")
                    .and_then(|v| v.as_bool())
                    .unwrap_or(true),
                return_errors: v
                    .get("return_errors")
                    .and_then(|v| v.as_bool())
                    .unwrap_or(true),
            }
        } else {
            BulkImportOptions::default()
        };

        let result = self
            .inner
            .bulk_insert_documents(&collection, docs, &opts)
            .map_err(convert_error)?;

        let errors: Vec<serde_json::Value> = result
            .errors
            .into_iter()
            .map(|e| serde_json::json!({ "id": e.id, "error": e.error }))
            .collect();

        Ok(serde_json::json!({
            "imported": result.imported,
            "failed": result.failed,
            "import_time_ms": result.import_time_ms,
            "errors": errors
        }))
    }

    /// Bulk upsert documents with optimized transaction batching.
    ///
    /// Options:
    /// - batch_size: Number of documents per transaction batch (default: 1000)
    /// - continue_on_error: Whether to continue on error (default: true)
    /// - return_errors: Whether to return individual errors (default: true)
    ///
    /// Returns:
    /// - imported: Number of documents successfully imported
    /// - failed: Number of documents that failed to import
    /// - import_time_ms: Time taken in milliseconds
    /// - errors: Array of { id, error } for failed documents
    #[napi]
    pub fn bulk_upsert(
        &self,
        collection: String,
        documents: Vec<serde_json::Value>,
        options: Option<serde_json::Value>,
    ) -> Result<serde_json::Value> {
        let docs: Vec<Document> = documents
            .into_iter()
            .map(|v| {
                let id = v
                    .get("id")
                    .and_then(|id| id.as_str())
                    .map(|s| s.to_string())
                    .unwrap_or_default();

                // Clone the data, removing the 'id' field since Document stores it separately
                let mut data = v.clone();
                if let Some(obj) = data.as_object_mut() {
                    obj.remove("id");
                }

                Document { id, data }
            })
            .collect();

        // Validate that all documents have IDs
        for doc in &docs {
            if doc.id.is_empty() {
                return Err(Error::from_reason("Each document must have an 'id' field"));
            }
        }

        let opts = if let Some(v) = options {
            BulkImportOptions {
                batch_size: v
                    .get("batch_size")
                    .and_then(|v| v.as_u64())
                    .map(|n| n as usize),
                continue_on_error: v
                    .get("continue_on_error")
                    .and_then(|v| v.as_bool())
                    .unwrap_or(true),
                return_errors: v
                    .get("return_errors")
                    .and_then(|v| v.as_bool())
                    .unwrap_or(true),
            }
        } else {
            BulkImportOptions::default()
        };

        let result = self
            .inner
            .bulk_upsert_documents(&collection, docs, &opts)
            .map_err(convert_error)?;

        let errors: Vec<serde_json::Value> = result
            .errors
            .into_iter()
            .map(|e| serde_json::json!({ "id": e.id, "error": e.error }))
            .collect();

        Ok(serde_json::json!({
            "imported": result.imported,
            "failed": result.failed,
            "import_time_ms": result.import_time_ms,
            "errors": errors
        }))
    }

    #[napi]
    pub fn get(&self, collection: String, id: String) -> Result<serde_json::Value> {
        let doc = self
            .inner
            .get_document(&collection, &id)
            .map_err(|e| Error::from_reason(e.to_string()))?;
        serde_json::to_value(&doc).map_err(|e| Error::from_reason(e.to_string()))
    }

    #[napi]
    pub fn list_documents(
        &self,
        collection: String,
        limit: Option<u32>,
        offset: Option<u32>,
    ) -> Result<serde_json::Value> {
        let docs = self
            .inner
            .list_documents(
                &collection,
                limit.unwrap_or(1000) as usize,
                offset.unwrap_or(0) as usize,
            )
            .map_err(|e| Error::from_reason(e.to_string()))?;
        serde_json::to_value(&docs).map_err(|e| Error::from_reason(e.to_string()))
    }

    #[napi]
    pub fn delete(&self, collection: String, id: String) -> Result<()> {
        self.inner
            .delete_document(&collection, &id)
            .map_err(|e| Error::from_reason(e.to_string()))
    }

    #[napi]
    pub fn search(
        &self,
        collection: String,
        query: String,
        options: Option<serde_json::Value>,
    ) -> Result<serde_json::Value> {
        let opts = if let Some(v) = options {
            SearchOptions {
                query_by: v
                    .get("query_by")
                    .and_then(|v| v.as_array())
                    .map(|arr| {
                        arr.iter()
                            .filter_map(|v| v.as_str().map(String::from))
                            .collect()
                    })
                    .unwrap_or_default(),
                filter_by: v
                    .get("filter_by")
                    .and_then(|v| v.as_str())
                    .map(String::from),
                sort_by: v.get("sort_by").and_then(|v| v.as_str()).map(String::from),
                limit: v.get("limit").and_then(|v| v.as_u64()).map(|n| n as usize),
                offset: v.get("offset").and_then(|v| v.as_u64()).map(|n| n as usize),
            }
        } else {
            SearchOptions::default()
        };

        let results = self
            .inner
            .search(&collection, &query, opts)
            .map_err(|e| Error::from_reason(e.to_string()))?;
        serde_json::to_value(&results).map_err(|e| Error::from_reason(e.to_string()))
    }

    #[napi]
    pub fn facets(
        &self,
        collection: String,
        fields: Vec<String>,
        filter_by: Option<String>,
    ) -> Result<serde_json::Value> {
        let results = self
            .inner
            .facets(&collection, &fields, filter_by.as_deref())
            .map_err(|e| Error::from_reason(e.to_string()))?;
        serde_json::to_value(&results).map_err(|e| Error::from_reason(e.to_string()))
    }

    #[napi]
    pub fn search_with_facets(
        &self,
        collection: String,
        query: String,
        facet_fields: Vec<String>,
        filter_by: Option<String>,
    ) -> Result<serde_json::Value> {
        let (hits, facets) = self
            .inner
            .search_with_facets(&collection, &query, &facet_fields, filter_by.as_deref())
            .map_err(|e| Error::from_reason(e.to_string()))?;

        let result = serde_json::json!({
            "hits": hits,
            "facets": facets
        });
        Ok(result)
    }

    #[napi]
    pub fn expand(
        &self,
        collection: String,
        seed_ids: Vec<String>,
        options: Option<serde_json::Value>,
    ) -> Result<serde_json::Value> {
        let opts = if let Some(v) = options {
            ExpandOptions {
                depth: v.get("depth").and_then(|v| v.as_u64()).unwrap_or(1) as usize,
                edge_types: v.get("edge_types").and_then(|v| v.as_array()).map(|arr| {
                    arr.iter()
                        .filter_map(|v| v.as_str().map(String::from))
                        .collect()
                }),
                max_nodes: v
                    .get("max_nodes")
                    .and_then(|v| v.as_u64())
                    .map(|n| n as usize),
            }
        } else {
            ExpandOptions {
                depth: 1,
                ..Default::default()
            }
        };

        let subgraph = self
            .inner
            .expand(&collection, &seed_ids, opts)
            .map_err(|e| Error::from_reason(e.to_string()))?;
        serde_json::to_value(&subgraph).map_err(|e| Error::from_reason(e.to_string()))
    }

    #[napi]
    pub fn traverse(
        &self,
        collection: String,
        seeds: Vec<String>,
        pattern: String,
        max_results: Option<u32>,
    ) -> Result<serde_json::Value> {
        let result = self
            .inner
            .traverse(
                &collection,
                &seeds,
                &pattern,
                max_results.map(|n| n as usize),
            )
            .map_err(|e| Error::from_reason(e.to_string()))?;
        serde_json::to_value(&result).map_err(|e| Error::from_reason(e.to_string()))
    }

    #[napi]
    pub fn compute_pagerank(
        &self,
        collection: String,
        damping: Option<f64>,
        iterations: Option<u32>,
    ) -> Result<()> {
        self.inner
            .compute_pagerank(&collection, damping, iterations)
            .map_err(|e| Error::from_reason(e.to_string()))
    }

    #[napi]
    pub fn get_pagerank(&self, collection: String, doc_id: String) -> Result<Option<f64>> {
        self.inner
            .get_pagerank(&collection, &doc_id)
            .map_err(|e| Error::from_reason(e.to_string()))
    }

    #[napi]
    pub fn top_by_pagerank(&self, collection: String, limit: u32) -> Result<serde_json::Value> {
        let top = self
            .inner
            .top_by_pagerank(&collection, limit as usize)
            .map_err(|e| Error::from_reason(e.to_string()))?;
        serde_json::to_value(&top).map_err(|e| Error::from_reason(e.to_string()))
    }

    #[napi]
    pub fn get_edges(&self, collection: String, source: String) -> Result<serde_json::Value> {
        let edges = self
            .inner
            .get_edges(&collection, &source)
            .map_err(|e| Error::from_reason(e.to_string()))?;
        serde_json::to_value(&edges).map_err(|e| Error::from_reason(e.to_string()))
    }

    // ==========================================
    // Temporal operations (Snapshots & Deltas)
    // ==========================================

    /// Check if temporal features are enabled for a collection
    #[napi]
    pub fn has_temporal(&self, collection: String) -> Result<bool> {
        self.inner
            .has_temporal(&collection)
            .map_err(|e| Error::from_reason(e.to_string()))
    }

    /// Enable temporal features for a collection.
    /// Creates an initial snapshot of the current state.
    #[napi]
    pub fn enable_temporal(&self, collection: String) -> Result<()> {
        self.inner
            .enable_temporal(&collection)
            .map_err(|e| Error::from_reason(e.to_string()))
    }

    /// Disable temporal features for a collection
    #[napi]
    pub fn disable_temporal(&self, collection: String) -> Result<()> {
        self.inner
            .disable_temporal(&collection)
            .map_err(|e| Error::from_reason(e.to_string()))
    }

    /// Commit a new snapshot of the current state.
    /// Automatically computes the Delta (diff) from the parent snapshot.
    ///
    /// Options:
    /// - name: Optional name for this snapshot
    /// - description: Optional description
    /// - metadata: Optional custom metadata object
    ///
    /// Returns the new snapshot ID.
    #[napi]
    pub fn commit_snapshot(
        &self,
        collection: String,
        options: Option<serde_json::Value>,
    ) -> Result<String> {
        let opts = if let Some(v) = options {
            CommitSnapshotOptions {
                name: v.get("name").and_then(|v| v.as_str()).map(String::from),
                description: v
                    .get("description")
                    .and_then(|v| v.as_str())
                    .map(String::from),
                metadata: v.get("metadata").cloned(),
                effective_at: v.get("effective_at").and_then(|v| v.as_i64()),
            }
        } else {
            CommitSnapshotOptions::default()
        };

        self.inner
            .commit_snapshot(&collection, &opts)
            .map_err(|e| Error::from_reason(e.to_string()))
    }

    /// Get the HEAD (most recent) snapshot for a collection
    #[napi]
    pub fn get_head_snapshot(&self, collection: String) -> Result<serde_json::Value> {
        let snapshot = self
            .inner
            .get_head_snapshot(&collection)
            .map_err(|e| Error::from_reason(e.to_string()))?;
        serde_json::to_value(&snapshot).map_err(|e| Error::from_reason(e.to_string()))
    }

    /// Get a specific snapshot by ID
    #[napi]
    pub fn get_snapshot(
        &self,
        collection: String,
        snapshot_id: String,
    ) -> Result<serde_json::Value> {
        let snapshot = self
            .inner
            .get_snapshot(&collection, &snapshot_id)
            .map_err(|e| Error::from_reason(e.to_string()))?;
        serde_json::to_value(&snapshot).map_err(|e| Error::from_reason(e.to_string()))
    }

    /// List snapshots for a collection
    ///
    /// Arguments:
    /// - collection: Collection name
    /// - branch: Optional branch name (defaults to "main")
    /// - limit: Maximum number of snapshots to return
    /// - offset: Number of snapshots to skip
    #[napi]
    pub fn list_snapshots(
        &self,
        collection: String,
        branch: Option<String>,
        limit: Option<u32>,
        offset: Option<u32>,
    ) -> Result<serde_json::Value> {
        let snapshots = self
            .inner
            .list_snapshots(
                &collection,
                branch.as_deref(),
                limit.unwrap_or(100) as usize,
                offset.unwrap_or(0) as usize,
            )
            .map_err(|e| Error::from_reason(e.to_string()))?;
        serde_json::to_value(&snapshots).map_err(|e| Error::from_reason(e.to_string()))
    }

    /// Get a document at a specific point in time (snapshot).
    /// Returns null if the document didn't exist or was deleted at that point.
    #[napi]
    pub fn get_document_at(
        &self,
        collection: String,
        doc_id: String,
        snapshot_id: String,
    ) -> Result<Option<serde_json::Value>> {
        self.inner
            .get_document_at(&collection, &doc_id, &snapshot_id)
            .map_err(|e| Error::from_reason(e.to_string()))
    }

    /// List all documents at a specific point in time (snapshot).
    /// Reconstructs the full state by walking the snapshot chain.
    #[napi]
    pub fn list_documents_at(
        &self,
        collection: String,
        snapshot_id: String,
        limit: Option<u32>,
        offset: Option<u32>,
    ) -> Result<Vec<serde_json::Value>> {
        self.inner
            .list_documents_at(
                &collection,
                &snapshot_id,
                limit.unwrap_or(100000),
                offset.unwrap_or(0),
            )
            .map_err(|e| Error::from_reason(e.to_string()))
    }

    /// Get the timeline of changes for a specific entity.
    /// Returns a chronological list of when and how the entity changed.
    ///
    /// Arguments:
    /// - collection: Collection name
    /// - doc_id: Document ID to get timeline for
    /// - include_data: Whether to include document data at each point
    #[napi]
    pub fn get_timeline(
        &self,
        collection: String,
        doc_id: String,
        include_data: Option<bool>,
    ) -> Result<serde_json::Value> {
        let timeline = self
            .inner
            .get_timeline(&collection, &doc_id, include_data.unwrap_or(false))
            .map_err(|e| Error::from_reason(e.to_string()))?;
        serde_json::to_value(&timeline).map_err(|e| Error::from_reason(e.to_string()))
    }

    /// Get the Delta (diff) between two snapshots.
    /// Returns all changes (created, modified, deleted) that occurred.
    #[napi]
    pub fn get_delta(
        &self,
        collection: String,
        from_snapshot: String,
        to_snapshot: String,
    ) -> Result<serde_json::Value> {
        let delta = self
            .inner
            .get_delta(&collection, &from_snapshot, &to_snapshot)
            .map_err(|e| Error::from_reason(e.to_string()))?;
        serde_json::to_value(&delta).map_err(|e| Error::from_reason(e.to_string()))
    }

    /// Set a report for a snapshot (e.g., LLM-generated summary)
    #[napi]
    pub fn set_snapshot_report(
        &self,
        collection: String,
        snapshot_id: String,
        report_type: String,
        content: serde_json::Value,
    ) -> Result<()> {
        self.inner
            .set_snapshot_report(&collection, &snapshot_id, &report_type, &content)
            .map_err(|e| Error::from_reason(e.to_string()))
    }

    /// Get a report for a snapshot
    #[napi]
    pub fn get_snapshot_report(
        &self,
        collection: String,
        snapshot_id: String,
        report_type: String,
    ) -> Result<Option<serde_json::Value>> {
        let report = self
            .inner
            .get_snapshot_report(&collection, &snapshot_id, &report_type)
            .map_err(|e| Error::from_reason(e.to_string()))?;
        match report {
            Some(r) => Ok(Some(
                serde_json::to_value(&r).map_err(|e| Error::from_reason(e.to_string()))?,
            )),
            None => Ok(None),
        }
    }

    /// Set a report for a delta (diff between snapshots)
    #[napi]
    pub fn set_delta_report(
        &self,
        collection: String,
        from_snapshot: String,
        to_snapshot: String,
        report_type: String,
        content: serde_json::Value,
    ) -> Result<()> {
        self.inner
            .set_delta_report(
                &collection,
                &from_snapshot,
                &to_snapshot,
                &report_type,
                &content,
            )
            .map_err(|e| Error::from_reason(e.to_string()))
    }

    /// Get a report for a delta
    #[napi]
    pub fn get_delta_report(
        &self,
        collection: String,
        from_snapshot: String,
        to_snapshot: String,
        report_type: String,
    ) -> Result<Option<serde_json::Value>> {
        let report = self
            .inner
            .get_delta_report(&collection, &from_snapshot, &to_snapshot, &report_type)
            .map_err(|e| Error::from_reason(e.to_string()))?;
        match report {
            Some(r) => Ok(Some(
                serde_json::to_value(&r).map_err(|e| Error::from_reason(e.to_string()))?,
            )),
            None => Ok(None),
        }
    }

    /// List all reports for a snapshot
    #[napi]
    pub fn list_snapshot_reports(
        &self,
        collection: String,
        snapshot_id: String,
    ) -> Result<serde_json::Value> {
        let reports = self
            .inner
            .list_snapshot_reports(&collection, &snapshot_id)
            .map_err(|e| Error::from_reason(e.to_string()))?;
        serde_json::to_value(&reports).map_err(|e| Error::from_reason(e.to_string()))
    }

    /// List all reports for a delta
    #[napi]
    pub fn list_delta_reports(
        &self,
        collection: String,
        from_snapshot: String,
        to_snapshot: String,
    ) -> Result<serde_json::Value> {
        let reports = self
            .inner
            .list_delta_reports(&collection, &from_snapshot, &to_snapshot)
            .map_err(|e| Error::from_reason(e.to_string()))?;
        serde_json::to_value(&reports).map_err(|e| Error::from_reason(e.to_string()))
    }

    /// Get the snapshot that was active at a specific timestamp.
    /// Returns the most recent snapshot created before or at the given timestamp.
    #[napi]
    pub fn get_snapshot_at_time(
        &self,
        collection: String,
        timestamp: i64,
    ) -> Result<serde_json::Value> {
        let snapshot = self
            .inner
            .get_snapshot_at_time(&collection, timestamp)
            .map_err(|e| Error::from_reason(e.to_string()))?;
        serde_json::to_value(&snapshot).map_err(|e| Error::from_reason(e.to_string()))
    }

    /// Search documents at a specific snapshot point in time.
    /// This searches the current FTS index but filters results to only include
    /// documents that existed at the specified snapshot.
    #[napi]
    pub fn search_at(
        &self,
        collection: String,
        query: String,
        snapshot_id: String,
        options: Option<serde_json::Value>,
    ) -> Result<serde_json::Value> {
        let opts = if let Some(v) = options {
            SearchOptions {
                query_by: v
                    .get("query_by")
                    .and_then(|v| v.as_array())
                    .map(|arr| {
                        arr.iter()
                            .filter_map(|v| v.as_str().map(String::from))
                            .collect()
                    })
                    .unwrap_or_default(),
                filter_by: v
                    .get("filter_by")
                    .and_then(|v| v.as_str())
                    .map(String::from),
                sort_by: v.get("sort_by").and_then(|v| v.as_str()).map(String::from),
                limit: v.get("limit").and_then(|v| v.as_u64()).map(|n| n as usize),
                offset: v.get("offset").and_then(|v| v.as_u64()).map(|n| n as usize),
            }
        } else {
            SearchOptions::default()
        };

        let results = self
            .inner
            .search_at(&collection, &query, &snapshot_id, opts)
            .map_err(|e| Error::from_reason(e.to_string()))?;
        serde_json::to_value(&results).map_err(|e| Error::from_reason(e.to_string()))
    }

    /// Expand graph from seed nodes at a specific snapshot point in time.
    /// This performs BFS traversal using the graph state as it was at the snapshot.
    #[napi]
    pub fn expand_at(
        &self,
        collection: String,
        seed_ids: Vec<String>,
        snapshot_id: String,
        options: Option<serde_json::Value>,
    ) -> Result<serde_json::Value> {
        let opts = if let Some(v) = options {
            ExpandOptions {
                depth: v.get("depth").and_then(|v| v.as_u64()).unwrap_or(1) as usize,
                edge_types: v.get("edge_types").and_then(|v| v.as_array()).map(|arr| {
                    arr.iter()
                        .filter_map(|v| v.as_str().map(String::from))
                        .collect()
                }),
                max_nodes: v
                    .get("max_nodes")
                    .and_then(|v| v.as_u64())
                    .map(|n| n as usize),
            }
        } else {
            ExpandOptions {
                depth: 1,
                ..Default::default()
            }
        };

        let subgraph = self
            .inner
            .expand_at(&collection, &seed_ids, &snapshot_id, opts)
            .map_err(|e| Error::from_reason(e.to_string()))?;
        serde_json::to_value(&subgraph).map_err(|e| Error::from_reason(e.to_string()))
    }

    /// Get all ghost (deleted) nodes in a collection.
    /// Ghost nodes are entities that were deleted but remain queryable for context.
    #[napi]
    pub fn get_ghost_nodes(&self, collection: String) -> Result<serde_json::Value> {
        let ghosts = self
            .inner
            .get_ghost_nodes(&collection)
            .map_err(|e| Error::from_reason(e.to_string()))?;
        serde_json::to_value(&ghosts).map_err(|e| Error::from_reason(e.to_string()))
    }

    /// Get ghost nodes that are related to the given seed nodes.
    /// Returns deleted entities that had edges to/from the seed nodes.
    #[napi]
    pub fn get_related_ghosts(
        &self,
        collection: String,
        seed_ids: Vec<String>,
    ) -> Result<serde_json::Value> {
        let ghosts = self
            .inner
            .get_related_ghosts(&collection, &seed_ids)
            .map_err(|e| Error::from_reason(e.to_string()))?;
        serde_json::to_value(&ghosts).map_err(|e| Error::from_reason(e.to_string()))
    }

    /// Expand graph from seed nodes with full temporal history.
    ///
    /// This returns not just the current graph state, but also:
    /// - The evolution of nodes across snapshots
    /// - Deltas showing what changed between snapshots
    /// - Ghost nodes that were deleted but are relevant to the query
    ///
    /// Options:
    /// - depth: Traversal depth (default: 1)
    /// - edge_types: Filter by edge types
    /// - max_nodes: Maximum number of nodes to return
    /// - snapshot_range: [from_snapshot_id, to_snapshot_id] or null for all
    /// - include_ghosts: Whether to include deleted nodes (default: false)
    /// - include_deltas: Whether to include delta details (default: false)
    #[napi]
    pub fn expand_with_history(
        &self,
        collection: String,
        seed_ids: Vec<String>,
        options: Option<serde_json::Value>,
    ) -> Result<serde_json::Value> {
        let opts = if let Some(v) = options {
            ExpandWithHistoryOptions {
                depth: v.get("depth").and_then(|v| v.as_u64()).unwrap_or(1) as usize,
                edge_types: v.get("edge_types").and_then(|v| v.as_array()).map(|arr| {
                    arr.iter()
                        .filter_map(|v| v.as_str().map(String::from))
                        .collect()
                }),
                max_nodes: v
                    .get("max_nodes")
                    .and_then(|v| v.as_u64())
                    .map(|n| n as usize),
                snapshot_range: v.get("snapshot_range").and_then(|v| {
                    v.as_array().and_then(|arr| {
                        if arr.len() == 2 {
                            let from = arr[0].as_str()?.to_string();
                            let to = arr[1].as_str()?.to_string();
                            Some((from, to))
                        } else {
                            None
                        }
                    })
                }),
                include_ghosts: v
                    .get("include_ghosts")
                    .and_then(|v| v.as_bool())
                    .unwrap_or(false),
                include_deltas: v
                    .get("include_deltas")
                    .and_then(|v| v.as_bool())
                    .unwrap_or(false),
            }
        } else {
            ExpandWithHistoryOptions {
                depth: 1,
                ..Default::default()
            }
        };

        let result = self
            .inner
            .expand_with_history(&collection, &seed_ids, &opts)
            .map_err(|e| Error::from_reason(e.to_string()))?;
        serde_json::to_value(&result).map_err(|e| Error::from_reason(e.to_string()))
    }
}
