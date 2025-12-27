//! BraneDB - Embedded search engine with native graph support
//!
//! "Query the surface. Access the bulk."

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
pub mod temporal;

pub use bulk::{BulkImportError, BulkImportOptions, BulkImportResult};
pub use collection::{CollectionInfo, CollectionSchema, FieldDef};
pub use document::Document;
pub use error::{Error, Result};
pub use facet::{FacetCount, FacetResult};
pub use graph::{Edge, ExpandOptions, GraphNode, Subgraph};
pub use path::{PathNode, PathPattern, PathResult};
pub use search::{SearchHit, SearchOptions, SearchResult};
pub use temporal::{
    CommitSnapshotOptions, Delta, DeltaChange, DeltaOperation, DeltaSummary, Report, Snapshot,
    TimelineEntry,
};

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
    // Temporal operations (Snapshots & Deltas)
    // ==========================================

    /// Check if temporal features are enabled for a collection
    pub fn has_temporal(&self, collection: &str) -> Result<bool> {
        self.storage.has_temporal(collection)
    }

    /// Enable temporal features for a collection
    ///
    /// This creates an initial snapshot of the current state.
    /// After enabling, changes can be tracked via `commit_snapshot()`.
    pub fn enable_temporal(&self, collection: &str) -> Result<()> {
        self.storage.enable_temporal(collection)
    }

    /// Disable temporal features for a collection
    pub fn disable_temporal(&self, collection: &str) -> Result<()> {
        self.storage.disable_temporal(collection)
    }

    /// Commit a new snapshot of the current state
    ///
    /// This captures the current state of the collection as a new snapshot,
    /// automatically computing the Delta (diff) from the parent snapshot.
    pub fn commit_snapshot(
        &self,
        collection: &str,
        options: &CommitSnapshotOptions,
    ) -> Result<String> {
        self.storage.commit_snapshot(collection, options)
    }

    /// Get the HEAD (most recent) snapshot for a collection
    pub fn get_head_snapshot(&self, collection: &str) -> Result<Snapshot> {
        self.storage.get_head_snapshot(collection)
    }

    /// Get a specific snapshot by ID
    pub fn get_snapshot(&self, collection: &str, snapshot_id: &str) -> Result<Snapshot> {
        self.storage.get_snapshot(collection, snapshot_id)
    }

    /// List snapshots for a collection
    pub fn list_snapshots(
        &self,
        collection: &str,
        branch: Option<&str>,
        limit: usize,
        offset: usize,
    ) -> Result<Vec<Snapshot>> {
        self.storage
            .list_snapshots(collection, branch, limit, offset)
    }

    /// Get a document at a specific point in time (snapshot)
    ///
    /// This walks up the snapshot chain to find the document's state
    /// at the specified snapshot. Returns None if the document didn't exist
    /// or was deleted at that point.
    pub fn get_document_at(
        &self,
        collection: &str,
        doc_id: &str,
        snapshot_id: &str,
    ) -> Result<Option<serde_json::Value>> {
        self.storage
            .get_document_at_snapshot(collection, doc_id, snapshot_id)
    }

    /// List all documents at a specific snapshot point in time
    ///
    /// This walks up the snapshot chain to reconstruct the full state
    /// of all documents at the specified snapshot.
    pub fn list_documents_at(
        &self,
        collection: &str,
        snapshot_id: &str,
        limit: u32,
        offset: u32,
    ) -> Result<Vec<serde_json::Value>> {
        self.storage
            .list_documents_at_snapshot(collection, snapshot_id, limit, offset)
    }

    /// Get the timeline of changes for a specific entity
    ///
    /// Returns a chronological list of when and how the entity changed
    /// across snapshots.
    pub fn get_timeline(
        &self,
        collection: &str,
        doc_id: &str,
        include_data: bool,
    ) -> Result<Vec<TimelineEntry>> {
        self.storage.get_timeline(collection, doc_id, include_data)
    }

    /// Get the Delta (diff) between two snapshots
    ///
    /// Returns all changes (created, modified, deleted) that occurred
    /// between the two snapshots.
    pub fn get_delta(
        &self,
        collection: &str,
        from_snapshot: &str,
        to_snapshot: &str,
    ) -> Result<Delta> {
        self.storage
            .get_delta(collection, from_snapshot, to_snapshot)
    }

    /// Set a report for a snapshot (e.g., LLM-generated summary)
    pub fn set_snapshot_report(
        &self,
        collection: &str,
        snapshot_id: &str,
        report_type: &str,
        content: &serde_json::Value,
    ) -> Result<()> {
        self.storage
            .set_snapshot_report(collection, snapshot_id, report_type, content)
    }

    /// Get a report for a snapshot
    pub fn get_snapshot_report(
        &self,
        collection: &str,
        snapshot_id: &str,
        report_type: &str,
    ) -> Result<Option<Report>> {
        self.storage
            .get_snapshot_report(collection, snapshot_id, report_type)
    }

    /// Set a report for a delta (diff between snapshots)
    pub fn set_delta_report(
        &self,
        collection: &str,
        from_snapshot: &str,
        to_snapshot: &str,
        report_type: &str,
        content: &serde_json::Value,
    ) -> Result<()> {
        self.storage
            .set_delta_report(collection, from_snapshot, to_snapshot, report_type, content)
    }

    /// Get a report for a delta
    pub fn get_delta_report(
        &self,
        collection: &str,
        from_snapshot: &str,
        to_snapshot: &str,
        report_type: &str,
    ) -> Result<Option<Report>> {
        self.storage
            .get_delta_report(collection, from_snapshot, to_snapshot, report_type)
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
    // Temporal features tests (Snapshots & Deltas)
    // ==========================================

    #[test]
    fn test_enable_temporal() {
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

        // Initially temporal features should not be enabled
        assert!(!db.has_temporal("entities").unwrap());

        // Enable temporal features
        db.enable_temporal("entities").unwrap();
        assert!(db.has_temporal("entities").unwrap());

        // Should have an initial snapshot
        let head = db.get_head_snapshot("entities").unwrap();
        assert!(head.id.starts_with("snap_"));
        assert!(head.parent_id.is_none());
        assert_eq!(head.branch, "main");
    }

    #[test]
    fn test_commit_snapshot_and_get_delta() {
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

        // Enable temporal features
        db.enable_temporal("entities").unwrap();
        let initial_snapshot = db.get_head_snapshot("entities").unwrap();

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

        // Commit a new snapshot
        let new_snapshot_id = db
            .commit_snapshot(
                "entities",
                &CommitSnapshotOptions {
                    name: Some("Added doc:2, modified doc:1".to_string()),
                    description: Some("Test commit".to_string()),
                    metadata: None,
                },
            )
            .unwrap();

        // Verify the new snapshot
        let new_snapshot = db.get_snapshot("entities", &new_snapshot_id).unwrap();
        assert_eq!(new_snapshot.parent_id, Some(initial_snapshot.id.clone()));

        // Get the Delta (diff)
        let delta = db
            .get_delta("entities", &initial_snapshot.id, &new_snapshot_id)
            .unwrap();

        assert_eq!(delta.summary.created, 1); // doc:2
        assert_eq!(delta.summary.modified, 1); // doc:1
        assert_eq!(delta.summary.deleted, 0);

        // Find the modified change
        let modified = delta.changes.iter().find(|c| c.doc_id == "doc:1").unwrap();
        assert_eq!(modified.operation, DeltaOperation::Modified);
        assert!(modified.field_changes.is_some());
    }

    #[test]
    fn test_get_document_at_snapshot() {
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

        db.enable_temporal("entities").unwrap();
        let snapshot_v1 = db.get_head_snapshot("entities").unwrap();

        // Modify and commit
        db.upsert_document(
            "entities",
            Document {
                id: "doc:1".to_string(),
                data: json!({"version": 2}),
            },
        )
        .unwrap();

        let snapshot_v2_id = db
            .commit_snapshot("entities", &CommitSnapshotOptions::default())
            .unwrap();

        // Get current document (should be version 2)
        let current = db.get_document("entities", "doc:1").unwrap();
        assert_eq!(current.data["version"], 2);

        // Get document at v1 snapshot (should be version 1)
        let at_v1 = db
            .get_document_at("entities", "doc:1", &snapshot_v1.id)
            .unwrap()
            .unwrap();
        assert_eq!(at_v1["version"], 1);

        // Get document at v2 snapshot (should be version 2)
        let at_v2 = db
            .get_document_at("entities", "doc:1", &snapshot_v2_id)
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

        db.enable_temporal("entities").unwrap();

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

            db.commit_snapshot(
                "entities",
                &CommitSnapshotOptions {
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
    fn test_snapshot_report() {
        let db = Brane::open(":memory:").unwrap();

        let schema = CollectionSchema {
            name: "entities".to_string(),
            fields: vec![],
            default_sorting_field: None,
        };
        db.create_collection(schema).unwrap();

        db.enable_temporal("entities").unwrap();
        let snapshot = db.get_head_snapshot("entities").unwrap();

        // Set a report
        let report_content = json!({
            "summary": "Initial state of the knowledge graph",
            "key_entities": ["doc:1", "doc:2"],
            "generated_by": "test"
        });

        db.set_snapshot_report("entities", &snapshot.id, "summary", &report_content)
            .unwrap();

        // Get the report
        let report = db
            .get_snapshot_report("entities", &snapshot.id, "summary")
            .unwrap()
            .unwrap();

        assert_eq!(report.report_type, "summary");
        assert_eq!(
            report.content["summary"],
            "Initial state of the knowledge graph"
        );
    }
}
