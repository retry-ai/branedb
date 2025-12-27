//! BraneDB - Embedded search engine with native graph support
//!
//! "Query the surface. Access the bulk."

pub mod brane;
pub mod bulk;
pub mod collection;
pub mod document;
pub mod error;
pub mod facet;
pub mod filter;
pub mod graph;
pub mod pagerank;
pub mod path;
pub mod search;
pub mod storage;

pub use brane::{
    Brane as BraneSnapshot, BraneString, CommitBraneOptions, Report, StringChange, StringOperation,
    StringSummary, TimelineEntry,
};
pub use bulk::{BulkImportError, BulkImportOptions, BulkImportResult};
pub use collection::{CollectionInfo, CollectionSchema, FieldDef};
pub use document::Document;
pub use error::{Error, Result};
pub use facet::{FacetCount, FacetResult};
pub use graph::{Edge, ExpandOptions, GraphNode, Subgraph};
pub use path::{PathNode, PathPattern, PathResult};
pub use search::{SearchHit, SearchOptions, SearchResult};

/// BraneDB database instance
pub struct Brane {
    storage: storage::Storage,
}

impl Brane {
    /// Open a database at the given path
    pub fn open(path: &str) -> Result<Self> {
        let storage = if path == ":memory:" {
            storage::Storage::memory()?
        } else {
            storage::Storage::open(path)?
        };
        Ok(Self { storage })
    }

    // Collection operations

    pub fn create_collection(&self, schema: CollectionSchema) -> Result<()> {
        self.storage.create_collection(&schema)
    }

    pub fn get_collection(&self, name: &str) -> Result<CollectionInfo> {
        self.storage.get_collection(name)
    }

    pub fn list_collections(&self) -> Result<Vec<CollectionInfo>> {
        self.storage.list_collections()
    }

    pub fn delete_collection(&self, name: &str) -> Result<()> {
        self.storage.delete_collection(name)
    }

    // Document operations

    pub fn insert_document(&self, collection: &str, doc: Document) -> Result<()> {
        self.storage.insert_document(collection, &doc)
    }

    pub fn upsert_document(&self, collection: &str, doc: Document) -> Result<()> {
        self.storage.upsert_document(collection, &doc)
    }

    pub fn get_document(&self, collection: &str, id: &str) -> Result<Document> {
        self.storage.get_document(collection, id)
    }

    pub fn list_documents(
        &self,
        collection: &str,
        limit: usize,
        offset: usize,
    ) -> Result<Vec<Document>> {
        self.storage.list_documents(collection, limit, offset)
    }

    pub fn delete_document(&self, collection: &str, id: &str) -> Result<()> {
        self.storage.delete_document(collection, id)
    }

    // Bulk operations

    /// Bulk insert documents with optimized transaction batching.
    ///
    /// This method inserts multiple documents in batches within transactions,
    /// providing 10-100x better performance than inserting documents one by one.
    ///
    /// # Example
    /// ```ignore
    /// let docs = vec![
    ///     Document { id: "1".into(), data: json!({"name": "Alice"}) },
    ///     Document { id: "2".into(), data: json!({"name": "Bob"}) },
    /// ];
    /// let result = db.bulk_insert_documents("users", docs, &BulkImportOptions::default())?;
    /// println!("Imported {} documents in {}ms", result.imported, result.import_time_ms);
    /// ```
    pub fn bulk_insert_documents<I>(
        &self,
        collection: &str,
        documents: I,
        options: &BulkImportOptions,
    ) -> Result<BulkImportResult>
    where
        I: IntoIterator<Item = Document>,
    {
        self.storage
            .bulk_insert_documents(collection, documents, options)
    }

    /// Bulk upsert documents with optimized transaction batching.
    ///
    /// This method upserts (insert or update) multiple documents in batches,
    /// providing 10-100x better performance than upserting documents one by one.
    ///
    /// # Example
    /// ```ignore
    /// let docs = vec![
    ///     Document { id: "1".into(), data: json!({"name": "Alice", "updated": true}) },
    ///     Document { id: "2".into(), data: json!({"name": "Bob", "updated": true}) },
    /// ];
    /// let result = db.bulk_upsert_documents("users", docs, &BulkImportOptions::default())?;
    /// println!("Imported {} documents in {}ms", result.imported, result.import_time_ms);
    /// ```
    pub fn bulk_upsert_documents<I>(
        &self,
        collection: &str,
        documents: I,
        options: &BulkImportOptions,
    ) -> Result<BulkImportResult>
    where
        I: IntoIterator<Item = Document>,
    {
        self.storage
            .bulk_upsert_documents(collection, documents, options)
    }

    // Search operations

    pub fn search(
        &self,
        collection: &str,
        query: &str,
        options: SearchOptions,
    ) -> Result<SearchResult> {
        self.storage.search(collection, query, &options)
    }

    // Facet operations

    pub fn facets(
        &self,
        collection: &str,
        fields: &[String],
        filter_by: Option<&str>,
    ) -> Result<Vec<FacetResult>> {
        self.storage.compute_facets(collection, fields, filter_by)
    }

    pub fn search_with_facets(
        &self,
        collection: &str,
        query: &str,
        facet_fields: &[String],
        filter_by: Option<&str>,
    ) -> Result<(Vec<SearchHit>, Vec<FacetResult>)> {
        self.storage
            .search_with_facets(collection, query, facet_fields, filter_by)
    }

    // Graph operations

    pub fn get_edges(&self, collection: &str, source: &str) -> Result<Vec<(String, String)>> {
        self.storage.get_edges(collection, source)
    }

    pub fn expand(
        &self,
        collection: &str,
        seed_ids: &[String],
        options: ExpandOptions,
    ) -> Result<Subgraph> {
        self.storage.expand(collection, seed_ids, &options)
    }

    // Path pattern operations

    pub fn traverse(
        &self,
        collection: &str,
        seeds: &[String],
        pattern: &str,
        max_results: Option<usize>,
    ) -> Result<PathResult> {
        let parsed = PathPattern::parse(pattern)?;
        self.storage
            .traverse_path(collection, seeds, &parsed, max_results.unwrap_or(1000))
    }

    // PageRank operations

    pub fn compute_pagerank(
        &self,
        collection: &str,
        damping: Option<f64>,
        iterations: Option<u32>,
    ) -> Result<()> {
        self.storage.compute_pagerank(
            collection,
            damping.unwrap_or(0.85),
            iterations.unwrap_or(20),
        )
    }

    pub fn get_pagerank(&self, collection: &str, doc_id: &str) -> Result<Option<f64>> {
        self.storage.get_pagerank(collection, doc_id)
    }

    pub fn top_by_pagerank(&self, collection: &str, limit: usize) -> Result<Vec<(String, f64)>> {
        self.storage.top_by_pagerank(collection, limit)
    }

    // ==========================================
    // Temporal operations (Branes & Strings)
    // ==========================================

    /// Check if branes (temporal features) are enabled for a collection
    pub fn has_branes(&self, collection: &str) -> Result<bool> {
        self.storage.has_branes(collection)
    }

    /// Enable temporal features for a collection
    ///
    /// This creates an initial brane snapshot of the current state.
    /// After enabling, changes can be tracked via `commit_brane()`.
    pub fn enable_branes(&self, collection: &str) -> Result<()> {
        self.storage.enable_branes(collection)
    }

    /// Disable temporal features for a collection
    pub fn disable_branes(&self, collection: &str) -> Result<()> {
        self.storage.disable_branes(collection)
    }

    /// Commit a new brane (snapshot) of the current state
    ///
    /// This captures the current state of the collection as a new brane,
    /// automatically computing the String (diff) from the parent brane.
    pub fn commit_brane(&self, collection: &str, options: &CommitBraneOptions) -> Result<String> {
        self.storage.commit_brane(collection, options)
    }

    /// Get the HEAD (most recent) brane for a collection
    pub fn get_head_brane(&self, collection: &str) -> Result<BraneSnapshot> {
        self.storage.get_head_brane(collection)
    }

    /// Get a specific brane by ID
    pub fn get_brane(&self, collection: &str, brane_id: &str) -> Result<BraneSnapshot> {
        self.storage.get_brane(collection, brane_id)
    }

    /// List branes for a collection
    pub fn list_branes(
        &self,
        collection: &str,
        branch: Option<&str>,
        limit: usize,
        offset: usize,
    ) -> Result<Vec<BraneSnapshot>> {
        self.storage.list_branes(collection, branch, limit, offset)
    }

    /// Get a document at a specific point in time (brane)
    ///
    /// This walks up the brane chain to find the document's state
    /// at the specified brane. Returns None if the document didn't exist
    /// or was deleted at that point.
    pub fn get_document_at(
        &self,
        collection: &str,
        doc_id: &str,
        brane_id: &str,
    ) -> Result<Option<serde_json::Value>> {
        self.storage
            .get_document_at_brane(collection, doc_id, brane_id)
    }

    /// List all documents at a specific brane point in time
    ///
    /// This walks up the brane chain to reconstruct the full state
    /// of all documents at the specified brane.
    pub fn list_documents_at(
        &self,
        collection: &str,
        brane_id: &str,
        limit: u32,
        offset: u32,
    ) -> Result<Vec<serde_json::Value>> {
        self.storage
            .list_documents_at_brane(collection, brane_id, limit, offset)
    }

    /// Get the timeline of changes for a specific entity
    ///
    /// Returns a chronological list of when and how the entity changed
    /// across branes.
    pub fn get_timeline(
        &self,
        collection: &str,
        doc_id: &str,
        include_data: bool,
    ) -> Result<Vec<TimelineEntry>> {
        self.storage.get_timeline(collection, doc_id, include_data)
    }

    /// Get the String (diff) between two branes
    ///
    /// Returns all changes (created, modified, deleted) that occurred
    /// between the two branes.
    pub fn get_string(
        &self,
        collection: &str,
        from_brane: &str,
        to_brane: &str,
    ) -> Result<BraneString> {
        self.storage.get_string(collection, from_brane, to_brane)
    }

    /// Set a report for a brane (e.g., LLM-generated summary)
    pub fn set_brane_report(
        &self,
        collection: &str,
        brane_id: &str,
        report_type: &str,
        content: &serde_json::Value,
    ) -> Result<()> {
        self.storage
            .set_brane_report(collection, brane_id, report_type, content)
    }

    /// Get a report for a brane
    pub fn get_brane_report(
        &self,
        collection: &str,
        brane_id: &str,
        report_type: &str,
    ) -> Result<Option<Report>> {
        self.storage
            .get_brane_report(collection, brane_id, report_type)
    }

    /// Set a report for a string (diff) between branes
    pub fn set_string_report(
        &self,
        collection: &str,
        from_brane: &str,
        to_brane: &str,
        report_type: &str,
        content: &serde_json::Value,
    ) -> Result<()> {
        self.storage
            .set_string_report(collection, from_brane, to_brane, report_type, content)
    }

    /// Get a report for a string
    pub fn get_string_report(
        &self,
        collection: &str,
        from_brane: &str,
        to_brane: &str,
        report_type: &str,
    ) -> Result<Option<Report>> {
        self.storage
            .get_string_report(collection, from_brane, to_brane, report_type)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn setup_test_db() -> Brane {
        let db = Brane::open(":memory:").unwrap();

        let schema = CollectionSchema {
            name: "entities".to_string(),
            fields: vec![],
            default_sorting_field: None,
        };
        db.create_collection(schema).unwrap();

        db.insert_document(
            "entities",
            Document {
                id: "company:1".to_string(),
                data: json!({
                    "name": "Acme Oy",
                    "type": "company",
                    "owns": ["domain:1"],
                    "classified_as": ["tol:62010"]
                }),
            },
        )
        .unwrap();

        db.insert_document(
            "entities",
            Document {
                id: "domain:1".to_string(),
                data: json!({
                    "name": "acme.fi",
                    "type": "domain",
                    "has_dns": ["dns:1"]
                }),
            },
        )
        .unwrap();

        db.insert_document(
            "entities",
            Document {
                id: "dns:1".to_string(),
                data: json!({
                    "name": "mail.acme.fi",
                    "type": "dns",
                    "record_type": "MX"
                }),
            },
        )
        .unwrap();

        db.insert_document(
            "entities",
            Document {
                id: "tol:62010".to_string(),
                data: json!({
                    "code": "62010",
                    "name": "Software development",
                    "type": "tol"
                }),
            },
        )
        .unwrap();

        db.insert_document(
            "entities",
            Document {
                id: "tol:620".to_string(),
                data: json!({
                    "code": "620",
                    "name": "Programming, consultancy",
                    "type": "tol",
                    "child_of": ["tol:62010"]
                }),
            },
        )
        .unwrap();

        db
    }

    #[test]
    fn test_create_collection() {
        let db = Brane::open(":memory:").unwrap();

        let schema = CollectionSchema {
            name: "companies".to_string(),
            fields: vec![FieldDef {
                name: "name".to_string(),
                field_type: "string".to_string(),
                optional: false,
                facet: false,
                sort: false,
            }],
            default_sorting_field: None,
        };

        db.create_collection(schema).unwrap();

        let info = db.get_collection("companies").unwrap();
        assert_eq!(info.name, "companies");
        assert_eq!(info.num_documents, 0);
    }

    #[test]
    fn test_insert_and_get_document() {
        let db = Brane::open(":memory:").unwrap();

        let schema = CollectionSchema {
            name: "companies".to_string(),
            fields: vec![],
            default_sorting_field: None,
        };
        db.create_collection(schema).unwrap();

        let doc = Document {
            id: "company:123".to_string(),
            data: json!({
                "name": "Acme Oy",
                "type": "company",
                "status": "active"
            }),
        };

        db.insert_document("companies", doc).unwrap();

        let retrieved = db.get_document("companies", "company:123").unwrap();
        assert_eq!(retrieved.id, "company:123");
        assert_eq!(retrieved.data["name"], "Acme Oy");
    }

    #[test]
    fn test_list_documents() {
        let db = Brane::open(":memory:").unwrap();

        let schema = CollectionSchema {
            name: "items".to_string(),
            fields: vec![],
            default_sorting_field: None,
        };
        db.create_collection(schema).unwrap();

        for i in 0..5 {
            db.insert_document(
                "items",
                Document {
                    id: format!("item:{}", i),
                    data: json!({ "name": format!("Item {}", i) }),
                },
            )
            .unwrap();
        }

        let docs = db.list_documents("items", 3, 0).unwrap();
        assert_eq!(docs.len(), 3);

        let docs = db.list_documents("items", 10, 3).unwrap();
        assert_eq!(docs.len(), 2);
    }

    #[test]
    fn test_document_with_edges() {
        let db = Brane::open(":memory:").unwrap();

        let schema = CollectionSchema {
            name: "entities".to_string(),
            fields: vec![],
            default_sorting_field: None,
        };
        db.create_collection(schema).unwrap();

        let company = Document {
            id: "company:123".to_string(),
            data: json!({
                "name": "Acme Oy",
                "owns": ["domain:acme.fi", "domain:acme.com"],
                "classified_as": ["tol:62010"]
            }),
        };

        db.insert_document("entities", company).unwrap();

        let edges = db.get_edges("entities", "company:123").unwrap();
        assert_eq!(edges.len(), 3);

        let owns_edges: Vec<_> = edges.iter().filter(|(_, t)| t == "owns").collect();
        assert_eq!(owns_edges.len(), 2);
    }

    #[test]
    fn test_full_text_search() {
        let db = Brane::open(":memory:").unwrap();

        let schema = CollectionSchema {
            name: "companies".to_string(),
            fields: vec![],
            default_sorting_field: None,
        };
        db.create_collection(schema).unwrap();

        db.insert_document(
            "companies",
            Document {
                id: "1".to_string(),
                data: json!({ "name": "Acme Software Oy", "description": "Software development" }),
            },
        )
        .unwrap();

        db.insert_document(
            "companies",
            Document {
                id: "2".to_string(),
                data: json!({ "name": "Globex Industries", "description": "Manufacturing" }),
            },
        )
        .unwrap();

        db.insert_document("companies", Document {
            id: "3".to_string(),
            data: json!({ "name": "TechCorp Software", "description": "Enterprise software solutions" }),
        }).unwrap();

        let results = db
            .search("companies", "software", SearchOptions::default())
            .unwrap();

        assert_eq!(results.found, 2);
        assert_eq!(results.hits.len(), 2);
    }

    #[test]
    fn test_graph_expand_depth_1() {
        let db = setup_test_db();

        let subgraph = db
            .expand(
                "entities",
                &["company:1".to_string()],
                ExpandOptions {
                    depth: 1,
                    ..Default::default()
                },
            )
            .unwrap();

        assert_eq!(subgraph.nodes.len(), 3);
        assert_eq!(subgraph.edges.len(), 2);
    }

    #[test]
    fn test_graph_expand_depth_2() {
        let db = setup_test_db();

        let subgraph = db
            .expand(
                "entities",
                &["company:1".to_string()],
                ExpandOptions {
                    depth: 2,
                    ..Default::default()
                },
            )
            .unwrap();

        assert_eq!(subgraph.nodes.len(), 5);
    }

    #[test]
    fn test_graph_expand_with_edge_filter() {
        let db = setup_test_db();

        let subgraph = db
            .expand(
                "entities",
                &["company:1".to_string()],
                ExpandOptions {
                    depth: 2,
                    edge_types: Some(vec!["owns".to_string(), "has_dns".to_string()]),
                    ..Default::default()
                },
            )
            .unwrap();

        assert_eq!(subgraph.nodes.len(), 3);

        for edge in &subgraph.edges {
            assert!(edge.edge_type == "owns" || edge.edge_type == "has_dns");
        }
    }

    #[test]
    fn test_graph_expand_max_nodes() {
        let db = setup_test_db();

        let subgraph = db
            .expand(
                "entities",
                &["company:1".to_string()],
                ExpandOptions {
                    depth: 10,
                    max_nodes: Some(3),
                    ..Default::default()
                },
            )
            .unwrap();

        // Should stop at or near the limit
        assert!(subgraph.nodes.len() <= 4); // Allow slight overshoot due to BFS batch
    }

    #[test]
    fn test_pagerank() {
        let db = setup_test_db();

        // Compute PageRank
        db.compute_pagerank("entities", None, None).unwrap();

        // Get top nodes
        let top = db.top_by_pagerank("entities", 5).unwrap();
        assert_eq!(top.len(), 5);

        // Most linked-to nodes should have higher rank
        // In our test data, tol:62010 is linked by both company:1 and tol:620
        let tol_rank = db.get_pagerank("entities", "tol:62010").unwrap();
        assert!(tol_rank.is_some());

        // Verify all ranks sum to ~1.0
        let total: f64 = top.iter().map(|(_, r)| r).sum();
        assert!((total - 1.0).abs() < 0.01);
    }

    // ==========================================
    // Temporal features tests (Branes & Strings)
    // ==========================================

    #[test]
    fn test_enable_branes() {
        let db = Brane::open(":memory:").unwrap();

        let schema = CollectionSchema {
            name: "entities".to_string(),
            fields: vec![],
            default_sorting_field: None,
        };
        db.create_collection(schema).unwrap();

        // Insert some initial documents
        db.insert_document(
            "entities",
            Document {
                id: "doc:1".to_string(),
                data: json!({"name": "Entity One", "status": "active"}),
            },
        )
        .unwrap();

        // Initially branes should not be enabled
        assert!(!db.has_branes("entities").unwrap());

        // Enable branes
        db.enable_branes("entities").unwrap();
        assert!(db.has_branes("entities").unwrap());

        // Should have an initial brane
        let head = db.get_head_brane("entities").unwrap();
        assert!(head.id.starts_with("brane_"));
        assert!(head.parent_id.is_none());
        assert_eq!(head.branch, "main");
    }

    #[test]
    fn test_commit_brane_and_get_string() {
        let db = Brane::open(":memory:").unwrap();

        let schema = CollectionSchema {
            name: "entities".to_string(),
            fields: vec![],
            default_sorting_field: None,
        };
        db.create_collection(schema).unwrap();

        // Insert initial document
        db.insert_document(
            "entities",
            Document {
                id: "doc:1".to_string(),
                data: json!({"name": "Original", "value": 100}),
            },
        )
        .unwrap();

        // Enable branes
        db.enable_branes("entities").unwrap();
        let initial_brane = db.get_head_brane("entities").unwrap();

        // Make some changes
        db.upsert_document(
            "entities",
            Document {
                id: "doc:1".to_string(),
                data: json!({"name": "Modified", "value": 200}),
            },
        )
        .unwrap();

        db.insert_document(
            "entities",
            Document {
                id: "doc:2".to_string(),
                data: json!({"name": "New Document"}),
            },
        )
        .unwrap();

        // Commit a new brane
        let new_brane_id = db
            .commit_brane(
                "entities",
                &CommitBraneOptions {
                    name: Some("Added doc:2, modified doc:1".to_string()),
                    description: Some("Test commit".to_string()),
                    metadata: None,
                },
            )
            .unwrap();

        // Verify the new brane
        let new_brane = db.get_brane("entities", &new_brane_id).unwrap();
        assert_eq!(new_brane.parent_id, Some(initial_brane.id.clone()));

        // Get the String (diff)
        let string = db
            .get_string("entities", &initial_brane.id, &new_brane_id)
            .unwrap();

        assert_eq!(string.summary.created, 1); // doc:2
        assert_eq!(string.summary.modified, 1); // doc:1
        assert_eq!(string.summary.deleted, 0);

        // Find the modified change
        let modified = string.changes.iter().find(|c| c.doc_id == "doc:1").unwrap();
        assert_eq!(modified.operation, StringOperation::Modified);
        assert!(modified.field_changes.is_some());
    }

    #[test]
    fn test_get_document_at_brane() {
        let db = Brane::open(":memory:").unwrap();

        let schema = CollectionSchema {
            name: "entities".to_string(),
            fields: vec![],
            default_sorting_field: None,
        };
        db.create_collection(schema).unwrap();

        // Insert initial document
        db.insert_document(
            "entities",
            Document {
                id: "doc:1".to_string(),
                data: json!({"version": 1}),
            },
        )
        .unwrap();

        db.enable_branes("entities").unwrap();
        let brane_v1 = db.get_head_brane("entities").unwrap();

        // Modify and commit
        db.upsert_document(
            "entities",
            Document {
                id: "doc:1".to_string(),
                data: json!({"version": 2}),
            },
        )
        .unwrap();

        let brane_v2_id = db
            .commit_brane("entities", &CommitBraneOptions::default())
            .unwrap();

        // Get current document (should be version 2)
        let current = db.get_document("entities", "doc:1").unwrap();
        assert_eq!(current.data["version"], 2);

        // Get document at v1 brane (should be version 1)
        let at_v1 = db
            .get_document_at("entities", "doc:1", &brane_v1.id)
            .unwrap()
            .unwrap();
        assert_eq!(at_v1["version"], 1);

        // Get document at v2 brane (should be version 2)
        let at_v2 = db
            .get_document_at("entities", "doc:1", &brane_v2_id)
            .unwrap()
            .unwrap();
        assert_eq!(at_v2["version"], 2);
    }

    #[test]
    fn test_get_timeline() {
        let db = Brane::open(":memory:").unwrap();

        let schema = CollectionSchema {
            name: "entities".to_string(),
            fields: vec![],
            default_sorting_field: None,
        };
        db.create_collection(schema).unwrap();

        // Create and track a document through multiple changes
        db.insert_document(
            "entities",
            Document {
                id: "doc:1".to_string(),
                data: json!({"stage": "initial"}),
            },
        )
        .unwrap();

        db.enable_branes("entities").unwrap();

        // Multiple modifications
        for i in 1..=3 {
            db.upsert_document(
                "entities",
                Document {
                    id: "doc:1".to_string(),
                    data: json!({"stage": format!("version_{}", i)}),
                },
            )
            .unwrap();

            db.commit_brane(
                "entities",
                &CommitBraneOptions {
                    name: Some(format!("Version {}", i)),
                    ..Default::default()
                },
            )
            .unwrap();
        }

        // Get timeline
        let timeline = db.get_timeline("entities", "doc:1", true).unwrap();

        // Should have 4 entries: initial + 3 modifications
        assert_eq!(timeline.len(), 4);
        assert_eq!(timeline[0].state, "created");
        assert_eq!(timeline[1].state, "modified");
        assert_eq!(timeline[2].state, "modified");
        assert_eq!(timeline[3].state, "modified");
    }

    #[test]
    fn test_brane_report() {
        let db = Brane::open(":memory:").unwrap();

        let schema = CollectionSchema {
            name: "entities".to_string(),
            fields: vec![],
            default_sorting_field: None,
        };
        db.create_collection(schema).unwrap();

        db.enable_branes("entities").unwrap();
        let brane = db.get_head_brane("entities").unwrap();

        // Set a report
        let report_content = json!({
            "summary": "Initial state of the knowledge graph",
            "key_entities": ["doc:1", "doc:2"],
            "generated_by": "test"
        });

        db.set_brane_report("entities", &brane.id, "summary", &report_content)
            .unwrap();

        // Get the report
        let report = db
            .get_brane_report("entities", &brane.id, "summary")
            .unwrap()
            .unwrap();

        assert_eq!(report.report_type, "summary");
        assert_eq!(
            report.content["summary"],
            "Initial state of the knowledge graph"
        );
    }
}
