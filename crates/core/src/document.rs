use crate::collection::ValidationResult;
use crate::{Error, Result};
use rusqlite::params;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::storage::Storage;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Document {
    pub id: String,
    #[serde(flatten)]
    pub data: Value,
}

/// Options for document insertion/update operations
#[derive(Debug, Clone, Default)]
pub struct DocumentOptions {
    /// Skip schema validation (default: false, i.e., validate if schema is strict)
    pub skip_validation: bool,
}

impl Storage {
    /// Insert a document with default options (validates against schema if strict)
    pub fn insert_document(&self, collection: &str, doc: &Document) -> Result<()> {
        self.insert_document_with_options(collection, doc, &DocumentOptions::default())
    }

    /// Insert a document with custom options
    pub fn insert_document_with_options(
        &self,
        collection: &str,
        doc: &Document,
        options: &DocumentOptions,
    ) -> Result<()> {
        // Validate against schema if not skipped
        if !options.skip_validation {
            self.validate_and_reject(collection, doc)?;
        }

        let now = chrono::Utc::now().timestamp();

        // The row, its FTS index, and its edges must land atomically — a partial
        // write would silently diverge search/graph state from stored documents.
        self.in_transaction(|s| {
            s.conn()
                .execute(
                    "INSERT INTO _documents (collection, id, data, created_at, updated_at)
                 VALUES (?1, ?2, ?3, ?4, ?5)",
                    params![collection, doc.id, doc.data.to_string(), now, now],
                )
                .map_err(|e| {
                    if let rusqlite::Error::SqliteFailure(err, _) = &e {
                        if err.code == rusqlite::ErrorCode::ConstraintViolation {
                            return Error::InvalidSchema(format!(
                                "Document '{}' already exists in '{}'",
                                doc.id, collection
                            ));
                        }
                    }
                    Error::Database(e)
                })?;

            // Index for full-text search
            s.index_document(collection, doc)?;

            // Extract and store edges
            s.extract_edges(collection, &doc.id, &doc.data)?;

            Ok(())
        })?;

        // OPTIMIZATION: Cache the newly inserted document (only after commit, so
        // the cache never holds a document that wasn't durably written).
        self.cache().cache_document(collection, doc);

        Ok(())
    }

    /// Upsert a document with default options (validates against schema if strict)
    pub fn upsert_document(&self, collection: &str, doc: &Document) -> Result<()> {
        self.upsert_document_with_options(collection, doc, &DocumentOptions::default())
    }

    /// Upsert a document with custom options
    pub fn upsert_document_with_options(
        &self,
        collection: &str,
        doc: &Document,
        options: &DocumentOptions,
    ) -> Result<()> {
        // Validate against schema if not skipped
        if !options.skip_validation {
            self.validate_and_reject(collection, doc)?;
        }

        let now = chrono::Utc::now().timestamp();

        // Upsert row, re-index, and rebuild edges atomically.
        self.in_transaction(|s| {
            s.conn().execute(
                "INSERT INTO _documents (collection, id, data, created_at, updated_at)
                 VALUES (?1, ?2, ?3, ?4, ?5)
                 ON CONFLICT(collection, id) DO UPDATE SET
                    data = excluded.data,
                    updated_at = excluded.updated_at",
                params![collection, doc.id, doc.data.to_string(), now, now],
            )?;

            // Re-index for full-text search
            s.index_document(collection, doc)?;

            // Clear old edges and extract new ones
            s.conn().execute(
                "DELETE FROM _edges WHERE collection = ?1 AND source = ?2",
                params![collection, doc.id],
            )?;
            s.extract_edges(collection, &doc.id, &doc.data)?;

            Ok(())
        })?;

        // OPTIMIZATION: Update cache with new document data (only after commit).
        self.cache().cache_document(collection, doc);

        Ok(())
    }

    /// Validate document and return error if validation fails on strict types
    fn validate_and_reject(&self, collection: &str, doc: &Document) -> Result<()> {
        let result = self.validate_document(collection, &doc.data)?;
        if !result.valid {
            let errors: Vec<String> = result
                .errors
                .iter()
                .map(|e| format!("{}: {}", e.field, e.message))
                .collect();
            return Err(Error::Validation(format!(
                "Document validation failed for type '{}': {}",
                result.doc_type.unwrap_or_else(|| "_unknown".to_string()),
                errors.join("; ")
            )));
        }
        Ok(())
    }

    /// Validate a document without inserting, returning detailed results
    pub fn validate_document_detailed(
        &self,
        collection: &str,
        doc: &Document,
    ) -> Result<ValidationResult> {
        self.validate_document(collection, &doc.data)
    }

    pub fn get_document(&self, collection: &str, id: &str) -> Result<Document> {
        // OPTIMIZATION: Check cache first for O(1) access
        if let Some(doc) = self.cache().get_document(collection, id) {
            return Ok(doc);
        }

        // Cache miss - query database
        let mut stmt = self
            .conn()
            .prepare("SELECT id, data FROM _documents WHERE collection = ?1 AND id = ?2")?;

        let mut rows = stmt.query(params![collection, id])?;

        if let Some(row) = rows.next()? {
            let id: String = row.get(0)?;
            let data_str: String = row.get(1)?;
            let data: Value = serde_json::from_str(&data_str)?;

            let doc = Document { id, data };

            // Cache the document for future lookups
            self.cache().cache_document(collection, &doc);

            Ok(doc)
        } else {
            Err(Error::NotFound(format!(
                "Document '{}' not found in '{}'",
                id, collection
            )))
        }
    }

    pub fn list_documents(
        &self,
        collection: &str,
        limit: usize,
        offset: usize,
    ) -> Result<Vec<Document>> {
        let mut stmt = self
            .conn()
            .prepare("SELECT id, data FROM _documents WHERE collection = ?1 LIMIT ?2 OFFSET ?3")?;

        let mut docs = Vec::new();
        let mut rows = stmt.query(params![collection, limit as i64, offset as i64])?;

        while let Some(row) = rows.next()? {
            let id: String = row.get(0)?;
            let data_str: String = row.get(1)?;
            let data: Value = serde_json::from_str(&data_str)?;
            docs.push(Document { id, data });
        }

        // OPTIMIZATION: Cache all retrieved documents
        self.cache().cache_documents(collection, &docs);

        Ok(docs)
    }

    /// Search for documents by ID pattern (case-insensitive substring match)
    pub fn search_documents_by_id(
        &self,
        collection: &str,
        pattern: &str,
        limit: usize,
    ) -> Result<Vec<Document>> {
        // Use LIKE for case-insensitive substring match on document ID
        let like_pattern = format!("%{}%", pattern.to_lowercase());

        let mut stmt = self.conn().prepare(
            "SELECT id, data FROM _documents WHERE collection = ?1 AND LOWER(id) LIKE ?2 LIMIT ?3",
        )?;

        let mut docs = Vec::new();
        let mut rows = stmt.query(params![collection, like_pattern, limit as i64])?;

        while let Some(row) = rows.next()? {
            let id: String = row.get(0)?;
            let data_str: String = row.get(1)?;
            let data: Value = serde_json::from_str(&data_str)?;
            docs.push(Document { id, data });
        }

        Ok(docs)
    }

    pub fn delete_document(&self, collection: &str, id: &str) -> Result<()> {
        // Remove the row, its FTS index entry, and its edges atomically. A
        // NotFound error rolls back the (no-op) transaction harmlessly.
        self.in_transaction(|s| {
            let changes = s.conn().execute(
                "DELETE FROM _documents WHERE collection = ?1 AND id = ?2",
                params![collection, id],
            )?;

            if changes == 0 {
                return Err(Error::NotFound(format!(
                    "Document '{}' not found in '{}'",
                    id, collection
                )));
            }

            // Remove from FTS index
            s.unindex_document(collection, id)?;

            // Delete associated edges
            s.conn().execute(
                "DELETE FROM _edges WHERE collection = ?1 AND (source = ?2 OR target = ?2)",
                params![collection, id],
            )?;

            Ok(())
        })?;

        // OPTIMIZATION: Invalidate cache entry (only after the delete committed).
        self.cache().invalidate_document(collection, id);

        Ok(())
    }

    pub(crate) fn extract_edges(
        &self,
        collection: &str,
        source_id: &str,
        data: &Value,
    ) -> Result<()> {
        if let Value::Object(map) = data {
            for (key, value) in map {
                if let Value::Array(arr) = value {
                    let all_strings = arr.iter().all(|v| v.is_string());
                    if all_strings && !arr.is_empty() {
                        for target in arr {
                            if let Value::String(target_id) = target {
                                self.conn().execute(
                                    "INSERT OR IGNORE INTO _edges (collection, source, target, edge_type) 
                                     VALUES (?1, ?2, ?3, ?4)",
                                    params![collection, source_id, target_id, key],
                                )?;
                            }
                        }
                    }
                }
            }
        }
        Ok(())
    }

    pub fn get_edges(&self, collection: &str, source: &str) -> Result<Vec<(String, String)>> {
        let mut stmt = self.conn().prepare(
            "SELECT target, edge_type FROM _edges WHERE collection = ?1 AND source = ?2",
        )?;

        let mut edges = Vec::new();
        let mut rows = stmt.query(params![collection, source])?;

        while let Some(row) = rows.next()? {
            edges.push((row.get(0)?, row.get(1)?));
        }

        Ok(edges)
    }

    /// Count total number of edges in a collection
    pub fn count_edges(&self, collection: &str) -> Result<usize> {
        let count: i64 = self.conn().query_row(
            "SELECT COUNT(*) FROM _edges WHERE collection = ?1",
            params![collection],
            |row| row.get(0),
        )?;
        Ok(count as usize)
    }
}
