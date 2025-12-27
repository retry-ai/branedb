//! Temporal features: Branes (snapshots) and Strings (diffs)
//!
//! Branes represent snapshots of the knowledge graph at points in time.
//! Strings capture the semantic diffs between branes.

use crate::storage::Storage;
use crate::{Error, Result};
use rusqlite::params;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::{HashMap, HashSet};

/// A Brane represents a snapshot of the knowledge graph at a point in time
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Brane {
    pub id: String,
    pub parent_id: Option<String>,
    pub branch: String,
    pub created_at: i64,
    pub metadata: Option<Value>,
}

/// Options for creating a new brane
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct CommitBraneOptions {
    pub name: Option<String>,
    pub description: Option<String>,
    pub metadata: Option<Value>,
}

/// A change record in a String (diff between branes)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StringChange {
    pub doc_id: String,
    pub operation: StringOperation,
    pub old_data: Option<Value>,
    pub new_data: Option<Value>,
    pub field_changes: Option<Value>,
}

/// Type of change operation
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum StringOperation {
    Created,
    Modified,
    Deleted,
    Renamed,
}

impl std::fmt::Display for StringOperation {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            StringOperation::Created => write!(f, "created"),
            StringOperation::Modified => write!(f, "modified"),
            StringOperation::Deleted => write!(f, "deleted"),
            StringOperation::Renamed => write!(f, "renamed"),
        }
    }
}

/// A String represents the diff between two branes
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BraneString {
    pub from_brane: String,
    pub to_brane: String,
    pub changes: Vec<StringChange>,
    pub summary: StringSummary,
}

/// Summary statistics for a String
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StringSummary {
    pub created: usize,
    pub modified: usize,
    pub deleted: usize,
}

/// Timeline entry for a single entity
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TimelineEntry {
    pub brane_id: String,
    pub timestamp: i64,
    pub state: String,
    pub data: Option<Value>,
    pub changes: Option<Value>,
}

/// Report attached to a brane or string
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Report {
    pub report_type: String,
    pub content: Value,
    pub created_at: i64,
}

impl Storage {
    // ==========================================
    // Collection temporal settings
    // ==========================================

    /// Check if branes are enabled for a collection
    pub fn has_branes(&self, collection: &str) -> Result<bool> {
        let mut stmt = self
            .conn()
            .prepare("SELECT schema FROM _collections WHERE name = ?1")?;

        let result: Option<String> = stmt.query_row(params![collection], |row| row.get(0)).ok();

        if let Some(schema_str) = result {
            let schema: Value = serde_json::from_str(&schema_str)?;
            Ok(schema
                .get("branes_enabled")
                .and_then(|v| v.as_bool())
                .unwrap_or(false))
        } else {
            Err(Error::NotFound(format!(
                "Collection '{}' not found",
                collection
            )))
        }
    }

    /// Enable temporal features for a collection
    pub fn enable_branes(&self, collection: &str) -> Result<()> {
        // Check if collection exists
        let mut stmt = self
            .conn()
            .prepare("SELECT schema FROM _collections WHERE name = ?1")?;

        let schema_str: String = stmt
            .query_row(params![collection], |row| row.get(0))
            .map_err(|_| Error::NotFound(format!("Collection '{}' not found", collection)))?;

        let mut schema: Value = serde_json::from_str(&schema_str)?;

        // Update schema with branes_enabled flag
        if let Value::Object(ref mut map) = schema {
            map.insert("branes_enabled".to_string(), Value::Bool(true));
        }

        let now = chrono::Utc::now().timestamp();
        self.conn().execute(
            "UPDATE _collections SET schema = ?1, updated_at = ?2 WHERE name = ?3",
            params![schema.to_string(), now, collection],
        )?;

        // Create initial brane from current state
        self.create_initial_brane(collection)?;

        Ok(())
    }

    /// Disable temporal features for a collection
    pub fn disable_branes(&self, collection: &str) -> Result<()> {
        let mut stmt = self
            .conn()
            .prepare("SELECT schema FROM _collections WHERE name = ?1")?;

        let schema_str: String = stmt
            .query_row(params![collection], |row| row.get(0))
            .map_err(|_| Error::NotFound(format!("Collection '{}' not found", collection)))?;

        let mut schema: Value = serde_json::from_str(&schema_str)?;

        if let Value::Object(ref mut map) = schema {
            map.insert("branes_enabled".to_string(), Value::Bool(false));
        }

        let now = chrono::Utc::now().timestamp();
        self.conn().execute(
            "UPDATE _collections SET schema = ?1, updated_at = ?2 WHERE name = ?3",
            params![schema.to_string(), now, collection],
        )?;

        Ok(())
    }

    // ==========================================
    // Brane operations
    // ==========================================

    /// Create the initial brane from current document state
    fn create_initial_brane(&self, collection: &str) -> Result<String> {
        let brane_id = format!(
            "brane_{}",
            &uuid::Uuid::new_v4().to_string().replace("-", "")[..12]
        );
        let now = chrono::Utc::now().timestamp();

        // Create the brane record
        self.conn().execute(
            "INSERT INTO _branes (collection, brane_id, parent_id, branch, created_at, metadata)
             VALUES (?1, ?2, NULL, 'main', ?3, ?4)",
            params![
                collection,
                brane_id,
                now,
                json!({"name": "Initial snapshot", "auto_generated": true}).to_string()
            ],
        )?;

        // Snapshot all current documents into _document_states
        self.conn().execute(
            "INSERT INTO _document_states (collection, brane_id, doc_id, state, data)
             SELECT collection, ?1, id, 'active', data
             FROM _documents WHERE collection = ?2",
            params![brane_id, collection],
        )?;

        // Snapshot all current edges into _edge_states
        self.conn().execute(
            "INSERT INTO _edge_states (collection, brane_id, source, target, edge_type, state)
             SELECT collection, ?1, source, target, edge_type, 'active'
             FROM _edges WHERE collection = ?2",
            params![brane_id, collection],
        )?;

        Ok(brane_id)
    }

    /// Commit a new brane from the current working state
    pub fn commit_brane(&self, collection: &str, options: &CommitBraneOptions) -> Result<String> {
        // Verify branes are enabled
        if !self.has_branes(collection)? {
            return Err(Error::InvalidSchema(format!(
                "Branes not enabled for collection '{}'. Call enable_branes() first.",
                collection
            )));
        }

        // Get the current HEAD brane
        let parent_brane = self.get_head_brane(collection)?;
        let parent_id = parent_brane.id.clone();

        // Generate new brane ID
        let brane_id = format!(
            "brane_{}",
            &uuid::Uuid::new_v4().to_string().replace("-", "")[..12]
        );
        let now = chrono::Utc::now().timestamp();

        // Build metadata
        let metadata = json!({
            "name": options.name.clone().unwrap_or_else(|| format!("Snapshot {}", now)),
            "description": options.description,
            "custom": options.metadata,
        });

        // Create the brane record
        self.conn().execute(
            "INSERT INTO _branes (collection, brane_id, parent_id, branch, created_at, metadata)
             VALUES (?1, ?2, ?3, 'main', ?4, ?5)",
            params![collection, brane_id, parent_id, now, metadata.to_string()],
        )?;

        // Compute and store the diff (String) between parent and current state
        self.compute_string(collection, &parent_id, &brane_id)?;

        // Snapshot changed documents (copy-on-write)
        // We store the current state of all documents that have changed since the parent brane
        self.snapshot_changed_documents(collection, &parent_id, &brane_id)?;

        Ok(brane_id)
    }

    /// Snapshot documents that changed since parent brane
    fn snapshot_changed_documents(
        &self,
        collection: &str,
        parent_brane_id: &str,
        new_brane_id: &str,
    ) -> Result<()> {
        // Get current documents
        let mut current_docs: HashMap<String, (String, i64)> = HashMap::new();
        {
            let mut stmt = self
                .conn()
                .prepare("SELECT id, data, updated_at FROM _documents WHERE collection = ?1")?;
            let mut rows = stmt.query(params![collection])?;
            while let Some(row) = rows.next()? {
                let id: String = row.get(0)?;
                let data: String = row.get(1)?;
                let updated_at: i64 = row.get(2)?;
                current_docs.insert(id, (data, updated_at));
            }
        }

        // Get parent brane state
        let parent_doc_ids: HashSet<String> = {
            let mut stmt = self.conn().prepare(
                "SELECT doc_id FROM _document_states WHERE collection = ?1 AND brane_id = ?2 AND state = 'active'",
            )?;
            let mut rows = stmt.query(params![collection, parent_brane_id])?;
            let mut ids = HashSet::new();
            while let Some(row) = rows.next()? {
                ids.insert(row.get(0)?);
            }
            ids
        };

        // Get parent document data for comparison
        let parent_docs = self.get_brane_documents_internal(collection, parent_brane_id)?;

        // Insert states for new/modified documents
        for (doc_id, (data, _)) in &current_docs {
            // Check if document existed in parent
            let existed_in_parent = parent_doc_ids.contains(doc_id);

            if !existed_in_parent {
                // New document
                self.conn().execute(
                    "INSERT INTO _document_states (collection, brane_id, doc_id, state, data)
                     VALUES (?1, ?2, ?3, 'active', ?4)",
                    params![collection, new_brane_id, doc_id, data],
                )?;
            } else {
                // Check if document was modified
                let current_value: serde_json::Value = serde_json::from_str(data)?;
                let parent_value = parent_docs.get(doc_id);

                if parent_value != Some(&current_value) {
                    // Modified document - snapshot the new state
                    self.conn().execute(
                        "INSERT INTO _document_states (collection, brane_id, doc_id, state, data)
                         VALUES (?1, ?2, ?3, 'active', ?4)",
                        params![collection, new_brane_id, doc_id, data],
                    )?;
                }
            }
        }

        // Mark deleted documents
        for doc_id in &parent_doc_ids {
            if !current_docs.contains_key(doc_id) {
                self.conn().execute(
                    "INSERT INTO _document_states (collection, brane_id, doc_id, state, data)
                     VALUES (?1, ?2, ?3, 'deleted', NULL)",
                    params![collection, new_brane_id, doc_id],
                )?;
            }
        }

        // Snapshot edge changes
        self.snapshot_changed_edges(collection, parent_brane_id, new_brane_id)?;

        Ok(())
    }

    /// Snapshot edges that changed since parent brane
    fn snapshot_changed_edges(
        &self,
        collection: &str,
        parent_brane_id: &str,
        new_brane_id: &str,
    ) -> Result<()> {
        // Get current edges
        let mut current_edges: HashSet<(String, String, String)> = HashSet::new();
        {
            let mut stmt = self
                .conn()
                .prepare("SELECT source, target, edge_type FROM _edges WHERE collection = ?1")?;
            let mut rows = stmt.query(params![collection])?;
            while let Some(row) = rows.next()? {
                current_edges.insert((row.get(0)?, row.get(1)?, row.get(2)?));
            }
        }

        // Get parent edges
        let mut parent_edges: HashSet<(String, String, String)> = HashSet::new();
        {
            let mut stmt = self.conn().prepare(
                "SELECT source, target, edge_type FROM _edge_states
                 WHERE collection = ?1 AND brane_id = ?2 AND state = 'active'",
            )?;
            let mut rows = stmt.query(params![collection, parent_brane_id])?;
            while let Some(row) = rows.next()? {
                parent_edges.insert((row.get(0)?, row.get(1)?, row.get(2)?));
            }
        }

        // Store new edges
        for (source, target, edge_type) in current_edges.difference(&parent_edges) {
            self.conn().execute(
                "INSERT INTO _edge_states (collection, brane_id, source, target, edge_type, state)
                 VALUES (?1, ?2, ?3, ?4, ?5, 'active')",
                params![collection, new_brane_id, source, target, edge_type],
            )?;
        }

        // Mark deleted edges
        for (source, target, edge_type) in parent_edges.difference(&current_edges) {
            self.conn().execute(
                "INSERT INTO _edge_states (collection, brane_id, source, target, edge_type, state)
                 VALUES (?1, ?2, ?3, ?4, ?5, 'deleted')",
                params![collection, new_brane_id, source, target, edge_type],
            )?;
        }

        Ok(())
    }

    /// Compute the String (diff) between two branes
    fn compute_string(&self, collection: &str, from_brane: &str, to_brane: &str) -> Result<()> {
        // Get documents in from_brane
        let from_docs = self.get_brane_documents_internal(collection, from_brane)?;

        // Get current documents (to_brane state)
        let mut to_docs: HashMap<String, Value> = HashMap::new();
        {
            let mut stmt = self
                .conn()
                .prepare("SELECT id, data FROM _documents WHERE collection = ?1")?;
            let mut rows = stmt.query(params![collection])?;
            while let Some(row) = rows.next()? {
                let id: String = row.get(0)?;
                let data_str: String = row.get(1)?;
                to_docs.insert(id, serde_json::from_str(&data_str)?);
            }
        }

        // Compute differences
        let from_ids: HashSet<_> = from_docs.keys().cloned().collect();
        let to_ids: HashSet<_> = to_docs.keys().cloned().collect();

        // Created documents
        for doc_id in to_ids.difference(&from_ids) {
            let new_data = to_docs.get(doc_id);
            self.conn().execute(
                "INSERT INTO _strings (collection, from_brane, to_brane, doc_id, operation, old_data, new_data, field_changes)
                 VALUES (?1, ?2, ?3, ?4, 'created', NULL, ?5, NULL)",
                params![
                    collection,
                    from_brane,
                    to_brane,
                    doc_id,
                    new_data.map(|v| v.to_string())
                ],
            )?;
        }

        // Deleted documents
        for doc_id in from_ids.difference(&to_ids) {
            let old_data = from_docs.get(doc_id);
            self.conn().execute(
                "INSERT INTO _strings (collection, from_brane, to_brane, doc_id, operation, old_data, new_data, field_changes)
                 VALUES (?1, ?2, ?3, ?4, 'deleted', ?5, NULL, NULL)",
                params![
                    collection,
                    from_brane,
                    to_brane,
                    doc_id,
                    old_data.map(|v| v.to_string())
                ],
            )?;
        }

        // Modified documents
        for doc_id in from_ids.intersection(&to_ids) {
            let old_data = from_docs.get(doc_id);
            let new_data = to_docs.get(doc_id);

            if old_data != new_data {
                let field_changes = self.compute_field_changes(old_data, new_data);
                self.conn().execute(
                    "INSERT INTO _strings (collection, from_brane, to_brane, doc_id, operation, old_data, new_data, field_changes)
                     VALUES (?1, ?2, ?3, ?4, 'modified', ?5, ?6, ?7)",
                    params![
                        collection,
                        from_brane,
                        to_brane,
                        doc_id,
                        old_data.map(|v| v.to_string()),
                        new_data.map(|v| v.to_string()),
                        field_changes.map(|v| v.to_string())
                    ],
                )?;
            }
        }

        Ok(())
    }

    /// Compute field-level changes between two documents
    fn compute_field_changes(
        &self,
        old_data: Option<&Value>,
        new_data: Option<&Value>,
    ) -> Option<Value> {
        let old = old_data?;
        let new = new_data?;

        let old_obj = old.as_object()?;
        let new_obj = new.as_object()?;

        let mut changes = serde_json::Map::new();

        // Check all fields in old
        for (key, old_val) in old_obj {
            if let Some(new_val) = new_obj.get(key) {
                if old_val != new_val {
                    changes.insert(key.clone(), json!({"old": old_val, "new": new_val}));
                }
            } else {
                changes.insert(key.clone(), json!({"old": old_val, "new": null}));
            }
        }

        // Check for new fields
        for (key, new_val) in new_obj {
            if !old_obj.contains_key(key) {
                changes.insert(key.clone(), json!({"old": null, "new": new_val}));
            }
        }

        if changes.is_empty() {
            None
        } else {
            Some(Value::Object(changes))
        }
    }

    /// Get documents at a specific brane (internal helper)
    fn get_brane_documents_internal(
        &self,
        collection: &str,
        brane_id: &str,
    ) -> Result<HashMap<String, Value>> {
        let mut docs: HashMap<String, Value> = HashMap::new();

        let mut stmt = self.conn().prepare(
            "SELECT doc_id, state, data FROM _document_states
             WHERE collection = ?1 AND brane_id = ?2",
        )?;
        let mut rows = stmt.query(params![collection, brane_id])?;

        while let Some(row) = rows.next()? {
            let doc_id: String = row.get(0)?;
            let state: String = row.get(1)?;
            let data_str: Option<String> = row.get(2)?;

            if state == "active" {
                if let Some(data_s) = data_str {
                    docs.insert(doc_id, serde_json::from_str(&data_s)?);
                }
            }
        }

        Ok(docs)
    }

    /// Get the HEAD (most recent) brane for a collection
    pub fn get_head_brane(&self, collection: &str) -> Result<Brane> {
        let mut stmt = self.conn().prepare(
            "SELECT brane_id, parent_id, branch, created_at, metadata
             FROM _branes
             WHERE collection = ?1 AND branch = 'main'
             ORDER BY created_at DESC
             LIMIT 1",
        )?;

        let result = stmt.query_row(params![collection], |row| {
            let metadata_str: Option<String> = row.get(4)?;
            Ok(Brane {
                id: row.get(0)?,
                parent_id: row.get(1)?,
                branch: row.get(2)?,
                created_at: row.get(3)?,
                metadata: metadata_str.and_then(|s| serde_json::from_str(&s).ok()),
            })
        });

        result.map_err(|_| {
            Error::NotFound(format!(
                "No branes found for collection '{}'. Enable branes first.",
                collection
            ))
        })
    }

    /// Get a specific brane by ID
    pub fn get_brane(&self, collection: &str, brane_id: &str) -> Result<Brane> {
        let mut stmt = self.conn().prepare(
            "SELECT brane_id, parent_id, branch, created_at, metadata
             FROM _branes
             WHERE collection = ?1 AND brane_id = ?2",
        )?;

        let result = stmt.query_row(params![collection, brane_id], |row| {
            let metadata_str: Option<String> = row.get(4)?;
            Ok(Brane {
                id: row.get(0)?,
                parent_id: row.get(1)?,
                branch: row.get(2)?,
                created_at: row.get(3)?,
                metadata: metadata_str.and_then(|s| serde_json::from_str(&s).ok()),
            })
        });

        result.map_err(|_| {
            Error::NotFound(format!(
                "Brane '{}' not found in collection '{}'",
                brane_id, collection
            ))
        })
    }

    /// List branes for a collection
    pub fn list_branes(
        &self,
        collection: &str,
        branch: Option<&str>,
        limit: usize,
        offset: usize,
    ) -> Result<Vec<Brane>> {
        let branch_filter = branch.unwrap_or("main");

        let mut stmt = self.conn().prepare(
            "SELECT brane_id, parent_id, branch, created_at, metadata
             FROM _branes
             WHERE collection = ?1 AND branch = ?2
             ORDER BY created_at DESC
             LIMIT ?3 OFFSET ?4",
        )?;

        let mut branes = Vec::new();
        let mut rows = stmt.query(params![
            collection,
            branch_filter,
            limit as i64,
            offset as i64
        ])?;

        while let Some(row) = rows.next()? {
            let metadata_str: Option<String> = row.get(4)?;
            branes.push(Brane {
                id: row.get(0)?,
                parent_id: row.get(1)?,
                branch: row.get(2)?,
                created_at: row.get(3)?,
                metadata: metadata_str.and_then(|s| serde_json::from_str(&s).ok()),
            });
        }

        Ok(branes)
    }

    // ==========================================
    // Point-in-time queries
    // ==========================================

    /// Get a document at a specific brane
    pub fn get_document_at_brane(
        &self,
        collection: &str,
        doc_id: &str,
        brane_id: &str,
    ) -> Result<Option<Value>> {
        // Walk up the brane chain until we find the document state
        let mut current_brane = brane_id.to_string();

        loop {
            // Check if document has state in this brane
            let mut stmt = self.conn().prepare(
                "SELECT state, data FROM _document_states
                 WHERE collection = ?1 AND brane_id = ?2 AND doc_id = ?3",
            )?;

            let result: Option<(String, Option<String>)> = stmt
                .query_row(params![collection, current_brane, doc_id], |row| {
                    Ok((row.get(0)?, row.get(1)?))
                })
                .ok();

            if let Some((state, data_str)) = result {
                if state == "deleted" {
                    return Ok(None);
                }
                if let Some(data_s) = data_str {
                    return Ok(Some(serde_json::from_str(&data_s)?));
                }
            }

            // Get parent brane
            let parent: Option<String> = self
                .conn()
                .query_row(
                    "SELECT parent_id FROM _branes WHERE collection = ?1 AND brane_id = ?2",
                    params![collection, current_brane],
                    |row| row.get(0),
                )
                .ok()
                .flatten();

            match parent {
                Some(p) => current_brane = p,
                None => break,
            }
        }

        // Document doesn't exist at this brane
        Ok(None)
    }

    /// List all documents at a specific brane point in time
    /// This walks the brane chain to reconstruct the full state
    pub fn list_documents_at_brane(
        &self,
        collection: &str,
        brane_id: &str,
        limit: u32,
        offset: u32,
    ) -> Result<Vec<Value>> {
        // First, get all unique document IDs that have ever existed
        // (from document_states across all branes in the chain)
        let mut all_doc_ids: std::collections::HashSet<String> = std::collections::HashSet::new();

        // Walk up the brane chain collecting all doc_ids
        let mut current_brane = Some(brane_id.to_string());
        while let Some(ref brane) = current_brane {
            let mut stmt = self.conn().prepare(
                "SELECT DISTINCT doc_id FROM _document_states
                 WHERE collection = ?1 AND brane_id = ?2",
            )?;
            let mut rows = stmt.query(params![collection, brane])?;
            while let Some(row) = rows.next()? {
                let doc_id: String = row.get(0)?;
                all_doc_ids.insert(doc_id);
            }

            // Get parent brane
            current_brane = self
                .conn()
                .query_row(
                    "SELECT parent_id FROM _branes WHERE collection = ?1 AND brane_id = ?2",
                    params![collection, brane],
                    |row| row.get(0),
                )
                .ok()
                .flatten();
        }

        // For each doc_id, get its state at the target brane
        let mut documents: Vec<Value> = Vec::new();
        let mut sorted_ids: Vec<_> = all_doc_ids.into_iter().collect();
        sorted_ids.sort();

        for doc_id in sorted_ids
            .into_iter()
            .skip(offset as usize)
            .take(limit as usize)
        {
            if let Some(doc) = self.get_document_at_brane(collection, &doc_id, brane_id)? {
                // Add the id back to the document
                if let Value::Object(mut obj) = doc {
                    obj.insert("id".to_string(), Value::String(doc_id));
                    documents.push(Value::Object(obj));
                }
            }
        }

        Ok(documents)
    }

    // ==========================================
    // Timeline queries
    // ==========================================

    /// Get the timeline of changes for a specific entity
    pub fn get_timeline(
        &self,
        collection: &str,
        doc_id: &str,
        include_data: bool,
    ) -> Result<Vec<TimelineEntry>> {
        let mut timeline = Vec::new();

        // Get all branes that mention this document
        let mut stmt = self.conn().prepare(
            "SELECT ds.brane_id, b.created_at, ds.state, ds.data
             FROM _document_states ds
             JOIN _branes b ON ds.collection = b.collection AND ds.brane_id = b.brane_id
             WHERE ds.collection = ?1 AND ds.doc_id = ?2
             ORDER BY b.created_at ASC",
        )?;

        let mut rows = stmt.query(params![collection, doc_id])?;
        let mut prev_state: Option<String> = None;

        while let Some(row) = rows.next()? {
            let brane_id: String = row.get(0)?;
            let timestamp: i64 = row.get(1)?;
            let state: String = row.get(2)?;
            let data_str: Option<String> = row.get(3)?;

            // Determine the state label
            let state_label = if prev_state.is_none() {
                "created"
            } else if state == "deleted" {
                "deleted"
            } else {
                "modified"
            };

            let data = if include_data {
                data_str.and_then(|s| serde_json::from_str(&s).ok())
            } else {
                None
            };

            // Get field changes from _strings if this is a modification
            let changes = if state_label == "modified" {
                self.get_string_field_changes(collection, &brane_id, doc_id)?
            } else {
                None
            };

            timeline.push(TimelineEntry {
                brane_id,
                timestamp,
                state: state_label.to_string(),
                data,
                changes,
            });

            prev_state = Some(state);
        }

        Ok(timeline)
    }

    /// Get field changes for a document from the _strings table
    fn get_string_field_changes(
        &self,
        collection: &str,
        to_brane: &str,
        doc_id: &str,
    ) -> Result<Option<Value>> {
        let mut stmt = self.conn().prepare(
            "SELECT field_changes FROM _strings
             WHERE collection = ?1 AND to_brane = ?2 AND doc_id = ?3",
        )?;

        let result: Option<Option<String>> = stmt
            .query_row(params![collection, to_brane, doc_id], |row| row.get(0))
            .ok();

        match result {
            Some(Some(changes_str)) => Ok(serde_json::from_str(&changes_str).ok()),
            _ => Ok(None),
        }
    }

    // ==========================================
    // String (diff) queries
    // ==========================================

    /// Get the String (diff) between two branes
    pub fn get_string(
        &self,
        collection: &str,
        from_brane: &str,
        to_brane: &str,
    ) -> Result<BraneString> {
        let mut changes = Vec::new();
        let mut created = 0;
        let mut modified = 0;
        let mut deleted = 0;

        let mut stmt = self.conn().prepare(
            "SELECT doc_id, operation, old_data, new_data, field_changes
             FROM _strings
             WHERE collection = ?1 AND from_brane = ?2 AND to_brane = ?3",
        )?;

        let mut rows = stmt.query(params![collection, from_brane, to_brane])?;

        while let Some(row) = rows.next()? {
            let doc_id: String = row.get(0)?;
            let operation_str: String = row.get(1)?;
            let old_data_str: Option<String> = row.get(2)?;
            let new_data_str: Option<String> = row.get(3)?;
            let field_changes_str: Option<String> = row.get(4)?;

            let operation = match operation_str.as_str() {
                "created" => {
                    created += 1;
                    StringOperation::Created
                }
                "modified" => {
                    modified += 1;
                    StringOperation::Modified
                }
                "deleted" => {
                    deleted += 1;
                    StringOperation::Deleted
                }
                "renamed" => StringOperation::Renamed,
                _ => StringOperation::Modified,
            };

            changes.push(StringChange {
                doc_id,
                operation,
                old_data: old_data_str.and_then(|s| serde_json::from_str(&s).ok()),
                new_data: new_data_str.and_then(|s| serde_json::from_str(&s).ok()),
                field_changes: field_changes_str.and_then(|s| serde_json::from_str(&s).ok()),
            });
        }

        Ok(BraneString {
            from_brane: from_brane.to_string(),
            to_brane: to_brane.to_string(),
            changes,
            summary: StringSummary {
                created,
                modified,
                deleted,
            },
        })
    }

    // ==========================================
    // Report operations
    // ==========================================

    /// Set a report for a brane
    pub fn set_brane_report(
        &self,
        collection: &str,
        brane_id: &str,
        report_type: &str,
        content: &Value,
    ) -> Result<()> {
        let now = chrono::Utc::now().timestamp();

        self.conn().execute(
            "INSERT INTO _brane_reports (collection, brane_id, report_type, content, created_at)
             VALUES (?1, ?2, ?3, ?4, ?5)
             ON CONFLICT(collection, brane_id, report_type) DO UPDATE SET
                content = excluded.content,
                created_at = excluded.created_at",
            params![collection, brane_id, report_type, content.to_string(), now],
        )?;

        Ok(())
    }

    /// Get a report for a brane
    pub fn get_brane_report(
        &self,
        collection: &str,
        brane_id: &str,
        report_type: &str,
    ) -> Result<Option<Report>> {
        let mut stmt = self.conn().prepare(
            "SELECT content, created_at FROM _brane_reports
             WHERE collection = ?1 AND brane_id = ?2 AND report_type = ?3",
        )?;

        let result = stmt
            .query_row(params![collection, brane_id, report_type], |row| {
                let content_str: String = row.get(0)?;
                let created_at: i64 = row.get(1)?;
                Ok((content_str, created_at))
            })
            .ok();

        match result {
            Some((content_str, created_at)) => Ok(Some(Report {
                report_type: report_type.to_string(),
                content: serde_json::from_str(&content_str)?,
                created_at,
            })),
            None => Ok(None),
        }
    }

    /// Set a report for a string
    pub fn set_string_report(
        &self,
        collection: &str,
        from_brane: &str,
        to_brane: &str,
        report_type: &str,
        content: &Value,
    ) -> Result<()> {
        let now = chrono::Utc::now().timestamp();

        self.conn().execute(
            "INSERT INTO _string_reports (collection, from_brane, to_brane, report_type, content, created_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)
             ON CONFLICT(collection, from_brane, to_brane, report_type) DO UPDATE SET
                content = excluded.content,
                created_at = excluded.created_at",
            params![collection, from_brane, to_brane, report_type, content.to_string(), now],
        )?;

        Ok(())
    }

    /// Get a report for a string
    pub fn get_string_report(
        &self,
        collection: &str,
        from_brane: &str,
        to_brane: &str,
        report_type: &str,
    ) -> Result<Option<Report>> {
        let mut stmt = self.conn().prepare(
            "SELECT content, created_at FROM _string_reports
             WHERE collection = ?1 AND from_brane = ?2 AND to_brane = ?3 AND report_type = ?4",
        )?;

        let result = stmt
            .query_row(
                params![collection, from_brane, to_brane, report_type],
                |row| {
                    let content_str: String = row.get(0)?;
                    let created_at: i64 = row.get(1)?;
                    Ok((content_str, created_at))
                },
            )
            .ok();

        match result {
            Some((content_str, created_at)) => Ok(Some(Report {
                report_type: report_type.to_string(),
                content: serde_json::from_str(&content_str)?,
                created_at,
            })),
            None => Ok(None),
        }
    }
}
