use branedb_core::{
    Brane as BraneCore, BulkImportOptions, CollectionSchema, Document, ExpandOptions, SearchOptions,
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
}
