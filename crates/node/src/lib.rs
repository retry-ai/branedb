use branedb_core::{
    Brane as BraneCore, BulkImportOptions, CollectionSchema, CommitBraneOptions, Document,
    ExpandOptions, SearchOptions,
};
use napi::bindgen_prelude::*;
use napi_derive::napi;

#[napi]
pub struct Brane {
    inner: BraneCore,
}

#[napi]
impl Brane {
    #[napi(constructor)]
    pub fn new(path: String) -> Result<Self> {
        let inner = BraneCore::open(&path).map_err(|e| Error::from_reason(e.to_string()))?;
        Ok(Self { inner })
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

    #[napi]
    pub fn insert(&self, collection: String, id: String, data: serde_json::Value) -> Result<()> {
        let doc = Document { id, data };
        self.inner
            .insert_document(&collection, doc)
            .map_err(|e| Error::from_reason(e.to_string()))
    }

    #[napi]
    pub fn upsert(&self, collection: String, id: String, data: serde_json::Value) -> Result<()> {
        let doc = Document { id, data };
        self.inner
            .upsert_document(&collection, doc)
            .map_err(|e| Error::from_reason(e.to_string()))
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
            .map_err(|e| Error::from_reason(e.to_string()))?;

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
            .map_err(|e| Error::from_reason(e.to_string()))?;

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
    // Temporal operations (Branes & Strings)
    // ==========================================

    /// Check if branes (temporal features) are enabled for a collection
    #[napi]
    pub fn has_branes(&self, collection: String) -> Result<bool> {
        self.inner
            .has_branes(&collection)
            .map_err(|e| Error::from_reason(e.to_string()))
    }

    /// Enable temporal features for a collection.
    /// Creates an initial brane snapshot of the current state.
    #[napi]
    pub fn enable_branes(&self, collection: String) -> Result<()> {
        self.inner
            .enable_branes(&collection)
            .map_err(|e| Error::from_reason(e.to_string()))
    }

    /// Disable temporal features for a collection
    #[napi]
    pub fn disable_branes(&self, collection: String) -> Result<()> {
        self.inner
            .disable_branes(&collection)
            .map_err(|e| Error::from_reason(e.to_string()))
    }

    /// Commit a new brane (snapshot) of the current state.
    /// Automatically computes the String (diff) from the parent brane.
    ///
    /// Options:
    /// - name: Optional name for this brane
    /// - description: Optional description
    /// - metadata: Optional custom metadata object
    ///
    /// Returns the new brane ID.
    #[napi]
    pub fn commit_brane(
        &self,
        collection: String,
        options: Option<serde_json::Value>,
    ) -> Result<String> {
        let opts = if let Some(v) = options {
            CommitBraneOptions {
                name: v.get("name").and_then(|v| v.as_str()).map(String::from),
                description: v
                    .get("description")
                    .and_then(|v| v.as_str())
                    .map(String::from),
                metadata: v.get("metadata").cloned(),
            }
        } else {
            CommitBraneOptions::default()
        };

        self.inner
            .commit_brane(&collection, &opts)
            .map_err(|e| Error::from_reason(e.to_string()))
    }

    /// Get the HEAD (most recent) brane for a collection
    #[napi]
    pub fn get_head_brane(&self, collection: String) -> Result<serde_json::Value> {
        let brane = self
            .inner
            .get_head_brane(&collection)
            .map_err(|e| Error::from_reason(e.to_string()))?;
        serde_json::to_value(&brane).map_err(|e| Error::from_reason(e.to_string()))
    }

    /// Get a specific brane by ID
    #[napi]
    pub fn get_brane(&self, collection: String, brane_id: String) -> Result<serde_json::Value> {
        let brane = self
            .inner
            .get_brane(&collection, &brane_id)
            .map_err(|e| Error::from_reason(e.to_string()))?;
        serde_json::to_value(&brane).map_err(|e| Error::from_reason(e.to_string()))
    }

    /// List branes for a collection
    ///
    /// Arguments:
    /// - collection: Collection name
    /// - branch: Optional branch name (defaults to "main")
    /// - limit: Maximum number of branes to return
    /// - offset: Number of branes to skip
    #[napi]
    pub fn list_branes(
        &self,
        collection: String,
        branch: Option<String>,
        limit: Option<u32>,
        offset: Option<u32>,
    ) -> Result<serde_json::Value> {
        let branes = self
            .inner
            .list_branes(
                &collection,
                branch.as_deref(),
                limit.unwrap_or(100) as usize,
                offset.unwrap_or(0) as usize,
            )
            .map_err(|e| Error::from_reason(e.to_string()))?;
        serde_json::to_value(&branes).map_err(|e| Error::from_reason(e.to_string()))
    }

    /// Get a document at a specific point in time (brane).
    /// Returns null if the document didn't exist or was deleted at that point.
    #[napi]
    pub fn get_document_at(
        &self,
        collection: String,
        doc_id: String,
        brane_id: String,
    ) -> Result<Option<serde_json::Value>> {
        self.inner
            .get_document_at(&collection, &doc_id, &brane_id)
            .map_err(|e| Error::from_reason(e.to_string()))
    }

    /// List all documents at a specific point in time (brane).
    /// Reconstructs the full state by walking the brane chain.
    #[napi]
    pub fn list_documents_at(
        &self,
        collection: String,
        brane_id: String,
        limit: Option<u32>,
        offset: Option<u32>,
    ) -> Result<Vec<serde_json::Value>> {
        self.inner
            .list_documents_at(
                &collection,
                &brane_id,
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

    /// Get the String (diff) between two branes.
    /// Returns all changes (created, modified, deleted) that occurred.
    #[napi]
    pub fn get_string(
        &self,
        collection: String,
        from_brane: String,
        to_brane: String,
    ) -> Result<serde_json::Value> {
        let string = self
            .inner
            .get_string(&collection, &from_brane, &to_brane)
            .map_err(|e| Error::from_reason(e.to_string()))?;
        serde_json::to_value(&string).map_err(|e| Error::from_reason(e.to_string()))
    }

    /// Set a report for a brane (e.g., LLM-generated summary)
    #[napi]
    pub fn set_brane_report(
        &self,
        collection: String,
        brane_id: String,
        report_type: String,
        content: serde_json::Value,
    ) -> Result<()> {
        self.inner
            .set_brane_report(&collection, &brane_id, &report_type, &content)
            .map_err(|e| Error::from_reason(e.to_string()))
    }

    /// Get a report for a brane
    #[napi]
    pub fn get_brane_report(
        &self,
        collection: String,
        brane_id: String,
        report_type: String,
    ) -> Result<Option<serde_json::Value>> {
        let report = self
            .inner
            .get_brane_report(&collection, &brane_id, &report_type)
            .map_err(|e| Error::from_reason(e.to_string()))?;
        match report {
            Some(r) => Ok(Some(
                serde_json::to_value(&r).map_err(|e| Error::from_reason(e.to_string()))?,
            )),
            None => Ok(None),
        }
    }

    /// Set a report for a string (diff between branes)
    #[napi]
    pub fn set_string_report(
        &self,
        collection: String,
        from_brane: String,
        to_brane: String,
        report_type: String,
        content: serde_json::Value,
    ) -> Result<()> {
        self.inner
            .set_string_report(&collection, &from_brane, &to_brane, &report_type, &content)
            .map_err(|e| Error::from_reason(e.to_string()))
    }

    /// Get a report for a string
    #[napi]
    pub fn get_string_report(
        &self,
        collection: String,
        from_brane: String,
        to_brane: String,
        report_type: String,
    ) -> Result<Option<serde_json::Value>> {
        let report = self
            .inner
            .get_string_report(&collection, &from_brane, &to_brane, &report_type)
            .map_err(|e| Error::from_reason(e.to_string()))?;
        match report {
            Some(r) => Ok(Some(
                serde_json::to_value(&r).map_err(|e| Error::from_reason(e.to_string()))?,
            )),
            None => Ok(None),
        }
    }
}
