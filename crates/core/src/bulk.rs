//! Bulk document operations with optimized transaction batching

use crate::{Document, Result};
use rusqlite::params;
use serde::{Deserialize, Serialize};

use crate::storage::Storage;

/// Result of a bulk import operation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BulkImportResult {
    /// Number of documents successfully imported
    pub imported: usize,
    /// Number of documents that failed to import
    pub failed: usize,
    /// Time taken in milliseconds
    pub import_time_ms: u64,
    /// Errors encountered during import (if any)
    pub errors: Vec<BulkImportError>,
}

/// An error that occurred during bulk import for a specific document
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BulkImportError {
    /// Document ID that failed
    pub id: String,
    /// Error message
    pub error: String,
}

/// Options for bulk import operations
#[derive(Debug, Clone, Default)]
pub struct BulkImportOptions {
    /// Batch size for transaction commits (default: 1000)
    pub batch_size: Option<usize>,
    /// Whether to continue on error (default: true)
    pub continue_on_error: bool,
    /// Whether to return individual errors (default: true)
    pub return_errors: bool,
}

impl Storage {
    /// Bulk insert documents with optimized transaction batching.
    ///
    /// Documents are inserted in batches within transactions for better performance.
    /// This can be 10-100x faster than inserting documents one by one.
    ///
    /// # Arguments
    /// * `collection` - The collection to insert into
    /// * `documents` - Iterator of documents to insert
    /// * `options` - Bulk import options
    ///
    /// # Returns
    /// A `BulkImportResult` containing statistics and any errors
    pub fn bulk_insert_documents<I>(
        &self,
        collection: &str,
        documents: I,
        options: &BulkImportOptions,
    ) -> Result<BulkImportResult>
    where
        I: IntoIterator<Item = Document>,
    {
        let start = std::time::Instant::now();
        let batch_size = options.batch_size.unwrap_or(1000);
        let mut imported = 0;
        let mut failed = 0;
        let mut errors = Vec::new();

        let now = chrono::Utc::now().timestamp();

        // OPTIMIZATION: Stream documents without collecting into Vec first
        // This reduces memory from O(total_documents) to O(batch_size)
        let mut chunk: Vec<Document> = Vec::with_capacity(batch_size);
        let mut should_stop = false;

        for doc in documents {
            if should_stop {
                break;
            }

            chunk.push(doc);

            if chunk.len() >= batch_size {
                let (batch_imported, batch_failed, batch_errors, stop) =
                    self.process_insert_batch(collection, &chunk, now, options)?;
                imported += batch_imported;
                failed += batch_failed;
                errors.extend(batch_errors);
                should_stop = stop;
                chunk.clear();
            }
        }

        // Process remaining documents in the last partial batch
        if !chunk.is_empty() && !should_stop {
            let (batch_imported, batch_failed, batch_errors, _) =
                self.process_insert_batch(collection, &chunk, now, options)?;
            imported += batch_imported;
            failed += batch_failed;
            errors.extend(batch_errors);
        }

        let import_time_ms = start.elapsed().as_millis() as u64;

        Ok(BulkImportResult {
            imported,
            failed,
            import_time_ms,
            errors,
        })
    }

    /// Bulk upsert documents with optimized transaction batching.
    ///
    /// Documents are upserted (insert or update) in batches within transactions.
    /// This can be 10-100x faster than upserting documents one by one.
    ///
    /// # Arguments
    /// * `collection` - The collection to upsert into
    /// * `documents` - Iterator of documents to upsert
    /// * `options` - Bulk import options
    ///
    /// # Returns
    /// A `BulkImportResult` containing statistics and any errors
    pub fn bulk_upsert_documents<I>(
        &self,
        collection: &str,
        documents: I,
        options: &BulkImportOptions,
    ) -> Result<BulkImportResult>
    where
        I: IntoIterator<Item = Document>,
    {
        let start = std::time::Instant::now();
        let batch_size = options.batch_size.unwrap_or(1000);
        let mut imported = 0;
        let mut failed = 0;
        let mut errors = Vec::new();

        let now = chrono::Utc::now().timestamp();

        // OPTIMIZATION: Stream documents without collecting into Vec first
        // This reduces memory from O(total_documents) to O(batch_size)
        let mut chunk: Vec<Document> = Vec::with_capacity(batch_size);
        let mut should_stop = false;

        for doc in documents {
            if should_stop {
                break;
            }

            chunk.push(doc);

            if chunk.len() >= batch_size {
                let (batch_imported, batch_failed, batch_errors, stop) =
                    self.process_upsert_batch(collection, &chunk, now, options)?;
                imported += batch_imported;
                failed += batch_failed;
                errors.extend(batch_errors);
                should_stop = stop;
                chunk.clear();
            }
        }

        // Process remaining documents in the last partial batch
        if !chunk.is_empty() && !should_stop {
            let (batch_imported, batch_failed, batch_errors, _) =
                self.process_upsert_batch(collection, &chunk, now, options)?;
            imported += batch_imported;
            failed += batch_failed;
            errors.extend(batch_errors);
        }

        let import_time_ms = start.elapsed().as_millis() as u64;

        Ok(BulkImportResult {
            imported,
            failed,
            import_time_ms,
            errors,
        })
    }

    /// Process a batch of documents for insertion within a transaction
    /// Returns (imported_count, failed_count, errors, should_stop)
    fn process_insert_batch(
        &self,
        collection: &str,
        chunk: &[Document],
        now: i64,
        options: &BulkImportOptions,
    ) -> Result<(usize, usize, Vec<BulkImportError>, bool)> {
        let mut imported = 0;
        let mut failed = 0;
        let mut errors = Vec::new();
        let mut should_stop = false;

        // Begin transaction for this batch
        self.conn().execute("BEGIN IMMEDIATE", [])?;
        let mut batch_success = true;

        for doc in chunk {
            let result = self.insert_document_in_batch(collection, doc, now);

            match result {
                Ok(_) => imported += 1,
                Err(e) => {
                    failed += 1;
                    if options.return_errors {
                        errors.push(BulkImportError {
                            id: doc.id.clone(),
                            error: e.to_string(),
                        });
                    }
                    if !options.continue_on_error {
                        self.conn().execute("ROLLBACK", [])?;
                        batch_success = false;
                        should_stop = true;
                        break;
                    }
                }
            }
        }

        // Commit the batch if we didn't rollback
        if batch_success || options.continue_on_error {
            self.conn().execute("COMMIT", [])?;
        }

        // If we're not continuing on error and we had a failure, stop processing
        if !options.continue_on_error && failed > 0 {
            should_stop = true;
        }

        Ok((imported, failed, errors, should_stop))
    }

    /// Process a batch of documents for upsertion within a transaction
    /// Returns (imported_count, failed_count, errors, should_stop)
    fn process_upsert_batch(
        &self,
        collection: &str,
        chunk: &[Document],
        now: i64,
        options: &BulkImportOptions,
    ) -> Result<(usize, usize, Vec<BulkImportError>, bool)> {
        let mut imported = 0;
        let mut failed = 0;
        let mut errors = Vec::new();
        let mut should_stop = false;

        // Begin transaction for this batch
        self.conn().execute("BEGIN IMMEDIATE", [])?;
        let mut batch_success = true;

        for doc in chunk {
            let result = self.upsert_document_in_batch(collection, doc, now);

            match result {
                Ok(_) => imported += 1,
                Err(e) => {
                    failed += 1;
                    if options.return_errors {
                        errors.push(BulkImportError {
                            id: doc.id.clone(),
                            error: e.to_string(),
                        });
                    }
                    if !options.continue_on_error {
                        self.conn().execute("ROLLBACK", [])?;
                        batch_success = false;
                        should_stop = true;
                        break;
                    }
                }
            }
        }

        // Commit the batch if we didn't rollback
        if batch_success || options.continue_on_error {
            self.conn().execute("COMMIT", [])?;
        }

        // If we're not continuing on error and we had a failure, stop processing
        if !options.continue_on_error && failed > 0 {
            should_stop = true;
        }

        Ok((imported, failed, errors, should_stop))
    }

    /// Internal method to insert a document within an existing transaction
    fn insert_document_in_batch(&self, collection: &str, doc: &Document, now: i64) -> Result<()> {
        // Insert document
        self.conn()
            .execute(
                "INSERT INTO _documents (collection, id, data, created_at, updated_at)
                 VALUES (?1, ?2, ?3, ?4, ?5)",
                params![collection, doc.id, doc.data.to_string(), now, now],
            )
            .map_err(|e| {
                if let rusqlite::Error::SqliteFailure(err, _) = &e {
                    if err.code == rusqlite::ErrorCode::ConstraintViolation {
                        return crate::Error::InvalidSchema(format!(
                            "Document '{}' already exists in '{}'",
                            doc.id, collection
                        ));
                    }
                }
                crate::Error::Database(e)
            })?;

        // Index for full-text search
        self.index_document(collection, doc)?;

        // Extract and store edges
        self.extract_edges(collection, &doc.id, &doc.data)?;

        Ok(())
    }

    /// Internal method to upsert a document within an existing transaction
    fn upsert_document_in_batch(&self, collection: &str, doc: &Document, now: i64) -> Result<()> {
        // Upsert document
        self.conn().execute(
            "INSERT INTO _documents (collection, id, data, created_at, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?5)
             ON CONFLICT(collection, id) DO UPDATE SET
                data = excluded.data,
                updated_at = excluded.updated_at",
            params![collection, doc.id, doc.data.to_string(), now, now],
        )?;

        // Re-index for full-text search
        self.index_document(collection, doc)?;

        // Clear old edges and extract new ones
        self.conn().execute(
            "DELETE FROM _edges WHERE collection = ?1 AND source = ?2",
            params![collection, doc.id],
        )?;
        self.extract_edges(collection, &doc.id, &doc.data)?;

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Brane, CollectionSchema};
    use serde_json::json;

    fn setup_test_db() -> Brane {
        let db = Brane::open(":memory:").unwrap();
        let schema = CollectionSchema {
            name: "test".to_string(),
            fields: vec![],
            default_sorting_field: None,
        };
        db.create_collection(schema).unwrap();
        db
    }

    #[test]
    fn test_bulk_insert_basic() {
        let db = setup_test_db();

        let docs: Vec<Document> = (0..100)
            .map(|i| Document {
                id: format!("doc:{}", i),
                data: json!({ "name": format!("Document {}", i), "value": i }),
            })
            .collect();

        let result = db
            .bulk_insert_documents("test", docs, &BulkImportOptions::default())
            .unwrap();

        assert_eq!(result.imported, 100);
        assert_eq!(result.failed, 0);
        assert!(result.errors.is_empty());

        // Verify documents are actually inserted
        let listed = db.list_documents("test", 200, 0).unwrap();
        assert_eq!(listed.len(), 100);
    }

    #[test]
    fn test_bulk_insert_with_duplicates() {
        let db = setup_test_db();

        // Insert initial document
        db.insert_document(
            "test",
            Document {
                id: "doc:5".to_string(),
                data: json!({ "name": "Existing" }),
            },
        )
        .unwrap();

        // Try to bulk insert including the duplicate
        let docs: Vec<Document> = (0..10)
            .map(|i| Document {
                id: format!("doc:{}", i),
                data: json!({ "name": format!("Document {}", i) }),
            })
            .collect();

        let result = db
            .bulk_insert_documents(
                "test",
                docs,
                &BulkImportOptions {
                    continue_on_error: true,
                    return_errors: true,
                    ..Default::default()
                },
            )
            .unwrap();

        assert_eq!(result.imported, 9); // All except the duplicate
        assert_eq!(result.failed, 1);
        assert_eq!(result.errors.len(), 1);
        assert_eq!(result.errors[0].id, "doc:5");
    }

    #[test]
    fn test_bulk_upsert_basic() {
        let db = setup_test_db();

        let docs: Vec<Document> = (0..100)
            .map(|i| Document {
                id: format!("doc:{}", i),
                data: json!({ "name": format!("Document {}", i), "value": i }),
            })
            .collect();

        let result = db
            .bulk_upsert_documents("test", docs, &BulkImportOptions::default())
            .unwrap();

        assert_eq!(result.imported, 100);
        assert_eq!(result.failed, 0);

        // Verify documents are actually inserted
        let listed = db.list_documents("test", 200, 0).unwrap();
        assert_eq!(listed.len(), 100);
    }

    #[test]
    fn test_bulk_upsert_updates_existing() {
        let db = setup_test_db();

        // Insert initial documents
        let initial_docs: Vec<Document> = (0..50)
            .map(|i| Document {
                id: format!("doc:{}", i),
                data: json!({ "name": format!("Initial {}", i), "version": 1 }),
            })
            .collect();

        db.bulk_insert_documents("test", initial_docs, &BulkImportOptions::default())
            .unwrap();

        // Upsert with overlapping IDs
        let update_docs: Vec<Document> = (25..75)
            .map(|i| Document {
                id: format!("doc:{}", i),
                data: json!({ "name": format!("Updated {}", i), "version": 2 }),
            })
            .collect();

        let result = db
            .bulk_upsert_documents("test", update_docs, &BulkImportOptions::default())
            .unwrap();

        assert_eq!(result.imported, 50);
        assert_eq!(result.failed, 0);

        // Verify total documents (50 initial - 25 overlap + 50 upserted = 75 total)
        let listed = db.list_documents("test", 100, 0).unwrap();
        assert_eq!(listed.len(), 75);

        // Verify an updated document has new data
        let doc = db.get_document("test", "doc:30").unwrap();
        assert_eq!(doc.data["version"], 2);
    }

    #[test]
    fn test_bulk_insert_with_edges() {
        let db = setup_test_db();

        let docs = vec![
            Document {
                id: "company:1".to_string(),
                data: json!({
                    "name": "Acme Corp",
                    "owns": ["domain:1", "domain:2"],
                }),
            },
            Document {
                id: "domain:1".to_string(),
                data: json!({
                    "name": "acme.com",
                    "has_dns": ["dns:1"],
                }),
            },
            Document {
                id: "domain:2".to_string(),
                data: json!({
                    "name": "acme.io",
                }),
            },
            Document {
                id: "dns:1".to_string(),
                data: json!({
                    "name": "mail.acme.com",
                }),
            },
        ];

        let result = db
            .bulk_insert_documents("test", docs, &BulkImportOptions::default())
            .unwrap();

        assert_eq!(result.imported, 4);

        // Verify edges were extracted
        let edges = db.get_edges("test", "company:1").unwrap();
        assert_eq!(edges.len(), 2);

        let edges = db.get_edges("test", "domain:1").unwrap();
        assert_eq!(edges.len(), 1);
    }

    #[test]
    fn test_bulk_insert_batching() {
        let db = setup_test_db();

        // Insert 2500 documents with batch size of 1000
        let docs: Vec<Document> = (0..2500)
            .map(|i| Document {
                id: format!("doc:{}", i),
                data: json!({ "index": i }),
            })
            .collect();

        let result = db
            .bulk_insert_documents(
                "test",
                docs,
                &BulkImportOptions {
                    batch_size: Some(1000),
                    ..Default::default()
                },
            )
            .unwrap();

        assert_eq!(result.imported, 2500);

        // Verify all documents
        let listed = db.list_documents("test", 3000, 0).unwrap();
        assert_eq!(listed.len(), 2500);
    }

    #[test]
    fn test_bulk_insert_stop_on_error() {
        let db = setup_test_db();

        // Insert a document that will cause a conflict
        db.insert_document(
            "test",
            Document {
                id: "doc:2".to_string(),
                data: json!({ "name": "Existing" }),
            },
        )
        .unwrap();

        // Try bulk insert with stop on error
        let docs: Vec<Document> = (0..10)
            .map(|i| Document {
                id: format!("doc:{}", i),
                data: json!({ "name": format!("Document {}", i) }),
            })
            .collect();

        let result = db
            .bulk_insert_documents(
                "test",
                docs,
                &BulkImportOptions {
                    continue_on_error: false,
                    return_errors: true,
                    batch_size: Some(5), // Small batch to test rollback
                },
            )
            .unwrap();

        // Should have stopped at the error (doc:2 is in first batch)
        assert!(result.failed > 0);
        assert!(result.imported < 10);
    }

    #[test]
    fn test_bulk_insert_searchable() {
        let db = setup_test_db();

        let docs = vec![
            Document {
                id: "doc:1".to_string(),
                data: json!({ "title": "Introduction to Rust Programming" }),
            },
            Document {
                id: "doc:2".to_string(),
                data: json!({ "title": "Advanced JavaScript Techniques" }),
            },
            Document {
                id: "doc:3".to_string(),
                data: json!({ "title": "Rust and WebAssembly" }),
            },
        ];

        db.bulk_insert_documents("test", docs, &BulkImportOptions::default())
            .unwrap();

        // Search should find indexed documents
        let results = db
            .search("test", "Rust", crate::SearchOptions::default())
            .unwrap();

        assert_eq!(results.found, 2);
    }

    #[test]
    fn test_bulk_upsert_with_edges_from_json() {
        // This test mimics how the Node.js binding processes documents:
        // - Documents come with id as a field
        // - We extract id and remove it from data
        let db = setup_test_db();

        // Simulate JSON documents as they would come from JavaScript
        let json_docs: Vec<serde_json::Value> = vec![
            json!({
                "id": "tol:62010",
                "code": "62010",
                "name": "Computer programming",
                "type": "tol",
                "child_of": ["tol:6201"]
            }),
            json!({
                "id": "tol:6201",
                "code": "6201",
                "name": "Programming activities",
                "type": "tol",
                "child_of": ["tol:620"]
            }),
            json!({
                "id": "tol:620",
                "code": "620",
                "name": "Computer programming, consultancy",
                "type": "tol"
            }),
        ];

        // Process like Node.js binding does
        let docs: Vec<Document> = json_docs
            .into_iter()
            .map(|v| {
                let id = v
                    .get("id")
                    .and_then(|id| id.as_str())
                    .map(|s| s.to_string())
                    .unwrap_or_default();

                let mut data = v.clone();
                if let Some(obj) = data.as_object_mut() {
                    obj.remove("id");
                }

                Document { id, data }
            })
            .collect();

        // Verify data structure before insert
        assert!(docs[0].data.is_object());
        assert!(docs[0].data.get("child_of").is_some());

        let result = db
            .bulk_upsert_documents("test", docs, &BulkImportOptions::default())
            .unwrap();

        assert_eq!(result.imported, 3);
        assert_eq!(result.failed, 0);

        // Verify edges were extracted
        let edges = db.get_edges("test", "tol:62010").unwrap();
        assert_eq!(edges.len(), 1, "Expected 1 edge from tol:62010");
        assert_eq!(edges[0].0, "tol:6201"); // target
        assert_eq!(edges[0].1, "child_of"); // edge_type

        let edges = db.get_edges("test", "tol:6201").unwrap();
        assert_eq!(edges.len(), 1, "Expected 1 edge from tol:6201");
        assert_eq!(edges[0].0, "tol:620"); // target

        // Test that expand() also returns edges
        let subgraph = db
            .expand(
                "test",
                &["tol:62010".to_string()],
                crate::ExpandOptions {
                    depth: 5,
                    ..Default::default()
                },
            )
            .unwrap();

        // Should find all 3 nodes via edges
        assert_eq!(subgraph.nodes.len(), 3, "Should expand to all 3 nodes");
        // Note: expand() returns edges from both outbound and inbound traversal,
        // so we may see duplicate edges (which is fine for visualization)
        assert!(subgraph.edges.len() >= 2, "Should have at least 2 edges");

        // Edges should contain both relationships
        let edge_pairs: Vec<(String, String)> = subgraph
            .edges
            .iter()
            .map(|e| (e.source.clone(), e.target.clone()))
            .collect();

        assert!(
            edge_pairs.contains(&("tol:62010".to_string(), "tol:6201".to_string())),
            "Should have edge from tol:62010 to tol:6201"
        );
        assert!(
            edge_pairs.contains(&("tol:6201".to_string(), "tol:620".to_string())),
            "Should have edge from tol:6201 to tol:620"
        );
    }
}
