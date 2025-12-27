//! Temporal features: Snapshots (point-in-time states) and Deltas (diffs)
//!
//! Snapshots represent the knowledge graph at points in time.
//! Deltas capture the semantic diffs between snapshots.

use crate::storage::Storage;
use crate::{Error, Result};
use rusqlite::params;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::{HashMap, HashSet};

/// A Snapshot represents the knowledge graph at a point in time
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Snapshot {
    pub id: String,
    pub parent_id: Option<String>,
    pub branch: String,
    pub created_at: i64,
    pub metadata: Option<Value>,
}

/// Options for creating a new snapshot
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct CommitSnapshotOptions {
    pub name: Option<String>,
    pub description: Option<String>,
    pub metadata: Option<Value>,
}

/// A change record in a Delta (diff between snapshots)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeltaChange {
    pub doc_id: String,
    pub operation: DeltaOperation,
    pub old_data: Option<Value>,
    pub new_data: Option<Value>,
    pub field_changes: Option<Value>,
}

/// Type of change operation
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum DeltaOperation {
    Created,
    Modified,
    Deleted,
    Renamed,
}

impl std::fmt::Display for DeltaOperation {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            DeltaOperation::Created => write!(f, "created"),
            DeltaOperation::Modified => write!(f, "modified"),
            DeltaOperation::Deleted => write!(f, "deleted"),
            DeltaOperation::Renamed => write!(f, "renamed"),
        }
    }
}

/// A Delta represents the diff between two snapshots
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Delta {
    pub from_snapshot: String,
    pub to_snapshot: String,
    pub changes: Vec<DeltaChange>,
    pub summary: DeltaSummary,
}

/// Summary statistics for a Delta
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeltaSummary {
    pub created: usize,
    pub modified: usize,
    pub deleted: usize,
}

/// Timeline entry for a single entity
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TimelineEntry {
    pub snapshot_id: String,
    pub timestamp: i64,
    pub state: String,
    pub data: Option<Value>,
    pub changes: Option<Value>,
}

/// Report attached to a snapshot or delta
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

    /// Check if temporal features are enabled for a collection
    pub fn has_temporal(&self, collection: &str) -> Result<bool> {
        let mut stmt = self
            .conn()
            .prepare("SELECT schema FROM _collections WHERE name = ?1")?;

        let result: Option<String> = stmt.query_row(params![collection], |row| row.get(0)).ok();

        if let Some(schema_str) = result {
            let schema: Value = serde_json::from_str(&schema_str)?;
            Ok(schema
                .get("temporal_enabled")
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
    ///
    /// This creates an initial snapshot of the current state.
    /// After enabling, changes can be tracked via `commit_snapshot()`.
    pub fn enable_temporal(&self, collection: &str) -> Result<()> {
        // Check if collection exists
        let mut stmt = self
            .conn()
            .prepare("SELECT schema FROM _collections WHERE name = ?1")?;

        let schema_str: String = stmt
            .query_row(params![collection], |row| row.get(0))
            .map_err(|_| Error::NotFound(format!("Collection '{}' not found", collection)))?;

        let mut schema: Value = serde_json::from_str(&schema_str)?;

        // Update schema with temporal_enabled flag
        if let Value::Object(ref mut map) = schema {
            map.insert("temporal_enabled".to_string(), Value::Bool(true));
        }

        let now = chrono::Utc::now().timestamp();
        self.conn().execute(
            "UPDATE _collections SET schema = ?1, updated_at = ?2 WHERE name = ?3",
            params![schema.to_string(), now, collection],
        )?;

        // Create initial snapshot from current state
        self.create_initial_snapshot(collection)?;

        Ok(())
    }

    /// Disable temporal features for a collection
    pub fn disable_temporal(&self, collection: &str) -> Result<()> {
        let mut stmt = self
            .conn()
            .prepare("SELECT schema FROM _collections WHERE name = ?1")?;

        let schema_str: String = stmt
            .query_row(params![collection], |row| row.get(0))
            .map_err(|_| Error::NotFound(format!("Collection '{}' not found", collection)))?;

        let mut schema: Value = serde_json::from_str(&schema_str)?;

        if let Value::Object(ref mut map) = schema {
            map.insert("temporal_enabled".to_string(), Value::Bool(false));
        }

        let now = chrono::Utc::now().timestamp();
        self.conn().execute(
            "UPDATE _collections SET schema = ?1, updated_at = ?2 WHERE name = ?3",
            params![schema.to_string(), now, collection],
        )?;

        Ok(())
    }

    // ==========================================
    // Snapshot operations
    // ==========================================

    /// Create the initial snapshot from current document state
    fn create_initial_snapshot(&self, collection: &str) -> Result<String> {
        let snapshot_id = format!(
            "snap_{}",
            &uuid::Uuid::new_v4().to_string().replace("-", "")[..12]
        );
        let now = chrono::Utc::now().timestamp();

        // Create the snapshot record
        self.conn().execute(
            "INSERT INTO _snapshots (collection, snapshot_id, parent_id, branch, created_at, metadata)
             VALUES (?1, ?2, NULL, 'main', ?3, ?4)",
            params![
                collection,
                snapshot_id,
                now,
                json!({"name": "Initial snapshot", "auto_generated": true}).to_string()
            ],
        )?;

        // Snapshot all current documents into _document_states
        self.conn().execute(
            "INSERT INTO _document_states (collection, snapshot_id, doc_id, state, data)
             SELECT collection, ?1, id, 'active', data
             FROM _documents WHERE collection = ?2",
            params![snapshot_id, collection],
        )?;

        // Snapshot all current edges into _edge_states
        self.conn().execute(
            "INSERT INTO _edge_states (collection, snapshot_id, source, target, edge_type, state)
             SELECT collection, ?1, source, target, edge_type, 'active'
             FROM _edges WHERE collection = ?2",
            params![snapshot_id, collection],
        )?;

        Ok(snapshot_id)
    }

    /// Commit a new snapshot from the current working state
    ///
    /// This captures the current state of the collection as a new snapshot,
    /// automatically computing the Delta (diff) from the parent snapshot.
    pub fn commit_snapshot(
        &self,
        collection: &str,
        options: &CommitSnapshotOptions,
    ) -> Result<String> {
        // Verify temporal features are enabled
        if !self.has_temporal(collection)? {
            return Err(Error::InvalidSchema(format!(
                "Temporal features not enabled for collection '{}'. Call enable_temporal() first.",
                collection
            )));
        }

        // Get the current HEAD snapshot
        let parent_snapshot = self.get_head_snapshot(collection)?;
        let parent_id = parent_snapshot.id.clone();

        // Generate new snapshot ID
        let snapshot_id = format!(
            "snap_{}",
            &uuid::Uuid::new_v4().to_string().replace("-", "")[..12]
        );
        let now = chrono::Utc::now().timestamp();

        // Build metadata
        let metadata = json!({
            "name": options.name.clone().unwrap_or_else(|| format!("Snapshot {}", now)),
            "description": options.description,
            "custom": options.metadata,
        });

        // Create the snapshot record
        self.conn().execute(
            "INSERT INTO _snapshots (collection, snapshot_id, parent_id, branch, created_at, metadata)
             VALUES (?1, ?2, ?3, 'main', ?4, ?5)",
            params![collection, snapshot_id, parent_id, now, metadata.to_string()],
        )?;

        // Compute and store the delta between parent and current state
        self.compute_delta(collection, &parent_id, &snapshot_id)?;

        // Snapshot changed documents (copy-on-write)
        // We store the current state of all documents that have changed since the parent snapshot
        self.snapshot_changed_documents(collection, &parent_id, &snapshot_id)?;

        Ok(snapshot_id)
    }

    /// Snapshot documents that changed since parent snapshot
    fn snapshot_changed_documents(
        &self,
        collection: &str,
        parent_snapshot_id: &str,
        new_snapshot_id: &str,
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

        // Get parent snapshot state
        let parent_doc_ids: HashSet<String> = {
            let mut stmt = self.conn().prepare(
                "SELECT doc_id FROM _document_states WHERE collection = ?1 AND snapshot_id = ?2 AND state = 'active'",
            )?;
            let mut rows = stmt.query(params![collection, parent_snapshot_id])?;
            let mut ids = HashSet::new();
            while let Some(row) = rows.next()? {
                ids.insert(row.get(0)?);
            }
            ids
        };

        // Get parent document data for comparison
        let parent_docs = self.get_snapshot_documents_internal(collection, parent_snapshot_id)?;

        // Insert states for new/modified documents
        for (doc_id, (data, _)) in &current_docs {
            // Check if document existed in parent
            let existed_in_parent = parent_doc_ids.contains(doc_id);

            if !existed_in_parent {
                // New document
                self.conn().execute(
                    "INSERT INTO _document_states (collection, snapshot_id, doc_id, state, data)
                     VALUES (?1, ?2, ?3, 'active', ?4)",
                    params![collection, new_snapshot_id, doc_id, data],
                )?;
            } else {
                // Check if document was modified
                let current_value: serde_json::Value = serde_json::from_str(data)?;
                let parent_value = parent_docs.get(doc_id);

                if parent_value != Some(&current_value) {
                    // Modified document - snapshot the new state
                    self.conn().execute(
                        "INSERT INTO _document_states (collection, snapshot_id, doc_id, state, data)
                         VALUES (?1, ?2, ?3, 'active', ?4)",
                        params![collection, new_snapshot_id, doc_id, data],
                    )?;
                }
            }
        }

        // Mark deleted documents
        for doc_id in &parent_doc_ids {
            if !current_docs.contains_key(doc_id) {
                self.conn().execute(
                    "INSERT INTO _document_states (collection, snapshot_id, doc_id, state, data)
                     VALUES (?1, ?2, ?3, 'deleted', NULL)",
                    params![collection, new_snapshot_id, doc_id],
                )?;
            }
        }

        // Snapshot edge changes
        self.snapshot_changed_edges(collection, parent_snapshot_id, new_snapshot_id)?;

        Ok(())
    }

    /// Snapshot edges that changed since parent snapshot
    fn snapshot_changed_edges(
        &self,
        collection: &str,
        parent_snapshot_id: &str,
        new_snapshot_id: &str,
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
                 WHERE collection = ?1 AND snapshot_id = ?2 AND state = 'active'",
            )?;
            let mut rows = stmt.query(params![collection, parent_snapshot_id])?;
            while let Some(row) = rows.next()? {
                parent_edges.insert((row.get(0)?, row.get(1)?, row.get(2)?));
            }
        }

        // Store new edges
        for (source, target, edge_type) in current_edges.difference(&parent_edges) {
            self.conn().execute(
                "INSERT INTO _edge_states (collection, snapshot_id, source, target, edge_type, state)
                 VALUES (?1, ?2, ?3, ?4, ?5, 'active')",
                params![collection, new_snapshot_id, source, target, edge_type],
            )?;
        }

        // Mark deleted edges
        for (source, target, edge_type) in parent_edges.difference(&current_edges) {
            self.conn().execute(
                "INSERT INTO _edge_states (collection, snapshot_id, source, target, edge_type, state)
                 VALUES (?1, ?2, ?3, ?4, ?5, 'deleted')",
                params![collection, new_snapshot_id, source, target, edge_type],
            )?;
        }

        Ok(())
    }

    /// Compute the Delta (diff) between two snapshots
    fn compute_delta(
        &self,
        collection: &str,
        from_snapshot: &str,
        to_snapshot: &str,
    ) -> Result<()> {
        // Get documents in from_snapshot
        let from_docs = self.get_snapshot_documents_internal(collection, from_snapshot)?;

        // Get current documents (to_snapshot state)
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
                "INSERT INTO _deltas (collection, from_snapshot, to_snapshot, doc_id, operation, old_data, new_data, field_changes)
                 VALUES (?1, ?2, ?3, ?4, 'created', NULL, ?5, NULL)",
                params![
                    collection,
                    from_snapshot,
                    to_snapshot,
                    doc_id,
                    new_data.map(|v| v.to_string())
                ],
            )?;
        }

        // Deleted documents
        for doc_id in from_ids.difference(&to_ids) {
            let old_data = from_docs.get(doc_id);
            self.conn().execute(
                "INSERT INTO _deltas (collection, from_snapshot, to_snapshot, doc_id, operation, old_data, new_data, field_changes)
                 VALUES (?1, ?2, ?3, ?4, 'deleted', ?5, NULL, NULL)",
                params![
                    collection,
                    from_snapshot,
                    to_snapshot,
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
                    "INSERT INTO _deltas (collection, from_snapshot, to_snapshot, doc_id, operation, old_data, new_data, field_changes)
                     VALUES (?1, ?2, ?3, ?4, 'modified', ?5, ?6, ?7)",
                    params![
                        collection,
                        from_snapshot,
                        to_snapshot,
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

    /// Get documents at a specific snapshot (internal helper)
    fn get_snapshot_documents_internal(
        &self,
        collection: &str,
        snapshot_id: &str,
    ) -> Result<HashMap<String, Value>> {
        let mut docs: HashMap<String, Value> = HashMap::new();

        let mut stmt = self.conn().prepare(
            "SELECT doc_id, state, data FROM _document_states
             WHERE collection = ?1 AND snapshot_id = ?2",
        )?;
        let mut rows = stmt.query(params![collection, snapshot_id])?;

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

    /// Get the HEAD (most recent) snapshot for a collection
    pub fn get_head_snapshot(&self, collection: &str) -> Result<Snapshot> {
        let mut stmt = self.conn().prepare(
            "SELECT snapshot_id, parent_id, branch, created_at, metadata
             FROM _snapshots
             WHERE collection = ?1 AND branch = 'main'
             ORDER BY created_at DESC
             LIMIT 1",
        )?;

        let result = stmt.query_row(params![collection], |row| {
            let metadata_str: Option<String> = row.get(4)?;
            Ok(Snapshot {
                id: row.get(0)?,
                parent_id: row.get(1)?,
                branch: row.get(2)?,
                created_at: row.get(3)?,
                metadata: metadata_str.and_then(|s| serde_json::from_str(&s).ok()),
            })
        });

        result.map_err(|_| {
            Error::NotFound(format!(
                "No snapshots found for collection '{}'. Enable temporal features first.",
                collection
            ))
        })
    }

    /// Get a specific snapshot by ID
    pub fn get_snapshot(&self, collection: &str, snapshot_id: &str) -> Result<Snapshot> {
        let mut stmt = self.conn().prepare(
            "SELECT snapshot_id, parent_id, branch, created_at, metadata
             FROM _snapshots
             WHERE collection = ?1 AND snapshot_id = ?2",
        )?;

        let result = stmt.query_row(params![collection, snapshot_id], |row| {
            let metadata_str: Option<String> = row.get(4)?;
            Ok(Snapshot {
                id: row.get(0)?,
                parent_id: row.get(1)?,
                branch: row.get(2)?,
                created_at: row.get(3)?,
                metadata: metadata_str.and_then(|s| serde_json::from_str(&s).ok()),
            })
        });

        result.map_err(|_| {
            Error::NotFound(format!(
                "Snapshot '{}' not found in collection '{}'",
                snapshot_id, collection
            ))
        })
    }

    /// List snapshots for a collection
    pub fn list_snapshots(
        &self,
        collection: &str,
        branch: Option<&str>,
        limit: usize,
        offset: usize,
    ) -> Result<Vec<Snapshot>> {
        let branch_filter = branch.unwrap_or("main");

        let mut stmt = self.conn().prepare(
            "SELECT snapshot_id, parent_id, branch, created_at, metadata
             FROM _snapshots
             WHERE collection = ?1 AND branch = ?2
             ORDER BY created_at DESC
             LIMIT ?3 OFFSET ?4",
        )?;

        let mut snapshots = Vec::new();
        let mut rows = stmt.query(params![
            collection,
            branch_filter,
            limit as i64,
            offset as i64
        ])?;

        while let Some(row) = rows.next()? {
            let metadata_str: Option<String> = row.get(4)?;
            snapshots.push(Snapshot {
                id: row.get(0)?,
                parent_id: row.get(1)?,
                branch: row.get(2)?,
                created_at: row.get(3)?,
                metadata: metadata_str.and_then(|s| serde_json::from_str(&s).ok()),
            });
        }

        Ok(snapshots)
    }

    // ==========================================
    // Point-in-time queries
    // ==========================================

    /// Get a document at a specific snapshot
    ///
    /// This walks up the snapshot chain to find the document's state
    /// at the specified snapshot. Returns None if the document didn't exist
    /// or was deleted at that point.
    pub fn get_document_at_snapshot(
        &self,
        collection: &str,
        doc_id: &str,
        snapshot_id: &str,
    ) -> Result<Option<Value>> {
        // Walk up the snapshot chain until we find the document state
        let mut current_snapshot = snapshot_id.to_string();

        loop {
            // Check if document has state in this snapshot
            let mut stmt = self.conn().prepare(
                "SELECT state, data FROM _document_states
                 WHERE collection = ?1 AND snapshot_id = ?2 AND doc_id = ?3",
            )?;

            let result: Option<(String, Option<String>)> = stmt
                .query_row(params![collection, current_snapshot, doc_id], |row| {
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

            // Get parent snapshot
            let parent: Option<String> = self
                .conn()
                .query_row(
                    "SELECT parent_id FROM _snapshots WHERE collection = ?1 AND snapshot_id = ?2",
                    params![collection, current_snapshot],
                    |row| row.get(0),
                )
                .ok()
                .flatten();

            match parent {
                Some(p) => current_snapshot = p,
                None => break,
            }
        }

        // Document doesn't exist at this snapshot
        Ok(None)
    }

    /// List all documents at a specific snapshot point in time
    ///
    /// This walks the snapshot chain to reconstruct the full state.
    pub fn list_documents_at_snapshot(
        &self,
        collection: &str,
        snapshot_id: &str,
        limit: u32,
        offset: u32,
    ) -> Result<Vec<Value>> {
        // First, get all unique document IDs that have ever existed
        // (from document_states across all snapshots in the chain)
        let mut all_doc_ids: std::collections::HashSet<String> = std::collections::HashSet::new();

        // Walk up the snapshot chain collecting all doc_ids
        let mut current_snapshot = Some(snapshot_id.to_string());
        while let Some(ref snapshot) = current_snapshot {
            let mut stmt = self.conn().prepare(
                "SELECT DISTINCT doc_id FROM _document_states
                 WHERE collection = ?1 AND snapshot_id = ?2",
            )?;
            let mut rows = stmt.query(params![collection, snapshot])?;
            while let Some(row) = rows.next()? {
                let doc_id: String = row.get(0)?;
                all_doc_ids.insert(doc_id);
            }

            // Get parent snapshot
            current_snapshot = self
                .conn()
                .query_row(
                    "SELECT parent_id FROM _snapshots WHERE collection = ?1 AND snapshot_id = ?2",
                    params![collection, snapshot],
                    |row| row.get(0),
                )
                .ok()
                .flatten();
        }

        // For each doc_id, get its state at the target snapshot
        let mut documents: Vec<Value> = Vec::new();
        let mut sorted_ids: Vec<_> = all_doc_ids.into_iter().collect();
        sorted_ids.sort();

        for doc_id in sorted_ids
            .into_iter()
            .skip(offset as usize)
            .take(limit as usize)
        {
            // Add the id back to the document
            if let Some(Value::Object(mut obj)) =
                self.get_document_at_snapshot(collection, &doc_id, snapshot_id)?
            {
                obj.insert("id".to_string(), Value::String(doc_id));
                documents.push(Value::Object(obj));
            }
        }

        Ok(documents)
    }

    // ==========================================
    // Timeline queries
    // ==========================================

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
        let mut timeline = Vec::new();

        // Get all snapshots that mention this document
        let mut stmt = self.conn().prepare(
            "SELECT ds.snapshot_id, s.created_at, ds.state, ds.data
             FROM _document_states ds
             JOIN _snapshots s ON ds.collection = s.collection AND ds.snapshot_id = s.snapshot_id
             WHERE ds.collection = ?1 AND ds.doc_id = ?2
             ORDER BY s.created_at ASC",
        )?;

        let mut rows = stmt.query(params![collection, doc_id])?;
        let mut prev_state: Option<String> = None;

        while let Some(row) = rows.next()? {
            let snapshot_id: String = row.get(0)?;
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

            // Get field changes from _deltas if this is a modification
            let changes = if state_label == "modified" {
                self.get_delta_field_changes(collection, &snapshot_id, doc_id)?
            } else {
                None
            };

            timeline.push(TimelineEntry {
                snapshot_id,
                timestamp,
                state: state_label.to_string(),
                data,
                changes,
            });

            prev_state = Some(state);
        }

        Ok(timeline)
    }

    /// Get field changes for a document from the _deltas table
    fn get_delta_field_changes(
        &self,
        collection: &str,
        to_snapshot: &str,
        doc_id: &str,
    ) -> Result<Option<Value>> {
        let mut stmt = self.conn().prepare(
            "SELECT field_changes FROM _deltas
             WHERE collection = ?1 AND to_snapshot = ?2 AND doc_id = ?3",
        )?;

        let result: Option<Option<String>> = stmt
            .query_row(params![collection, to_snapshot, doc_id], |row| row.get(0))
            .ok();

        match result {
            Some(Some(changes_str)) => Ok(serde_json::from_str(&changes_str).ok()),
            _ => Ok(None),
        }
    }

    // ==========================================
    // Delta (diff) queries
    // ==========================================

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
        let mut changes = Vec::new();
        let mut created = 0;
        let mut modified = 0;
        let mut deleted = 0;

        let mut stmt = self.conn().prepare(
            "SELECT doc_id, operation, old_data, new_data, field_changes
             FROM _deltas
             WHERE collection = ?1 AND from_snapshot = ?2 AND to_snapshot = ?3",
        )?;

        let mut rows = stmt.query(params![collection, from_snapshot, to_snapshot])?;

        while let Some(row) = rows.next()? {
            let doc_id: String = row.get(0)?;
            let operation_str: String = row.get(1)?;
            let old_data_str: Option<String> = row.get(2)?;
            let new_data_str: Option<String> = row.get(3)?;
            let field_changes_str: Option<String> = row.get(4)?;

            let operation = match operation_str.as_str() {
                "created" => {
                    created += 1;
                    DeltaOperation::Created
                }
                "modified" => {
                    modified += 1;
                    DeltaOperation::Modified
                }
                "deleted" => {
                    deleted += 1;
                    DeltaOperation::Deleted
                }
                "renamed" => DeltaOperation::Renamed,
                _ => DeltaOperation::Modified,
            };

            changes.push(DeltaChange {
                doc_id,
                operation,
                old_data: old_data_str.and_then(|s| serde_json::from_str(&s).ok()),
                new_data: new_data_str.and_then(|s| serde_json::from_str(&s).ok()),
                field_changes: field_changes_str.and_then(|s| serde_json::from_str(&s).ok()),
            });
        }

        Ok(Delta {
            from_snapshot: from_snapshot.to_string(),
            to_snapshot: to_snapshot.to_string(),
            changes,
            summary: DeltaSummary {
                created,
                modified,
                deleted,
            },
        })
    }

    // ==========================================
    // Report operations
    // ==========================================

    /// Set a report for a snapshot
    pub fn set_snapshot_report(
        &self,
        collection: &str,
        snapshot_id: &str,
        report_type: &str,
        content: &Value,
    ) -> Result<()> {
        let now = chrono::Utc::now().timestamp();

        self.conn().execute(
            "INSERT INTO _snapshot_reports (collection, snapshot_id, report_type, content, created_at)
             VALUES (?1, ?2, ?3, ?4, ?5)
             ON CONFLICT(collection, snapshot_id, report_type) DO UPDATE SET
                content = excluded.content,
                created_at = excluded.created_at",
            params![collection, snapshot_id, report_type, content.to_string(), now],
        )?;

        Ok(())
    }

    /// Get a report for a snapshot
    pub fn get_snapshot_report(
        &self,
        collection: &str,
        snapshot_id: &str,
        report_type: &str,
    ) -> Result<Option<Report>> {
        let mut stmt = self.conn().prepare(
            "SELECT content, created_at FROM _snapshot_reports
             WHERE collection = ?1 AND snapshot_id = ?2 AND report_type = ?3",
        )?;

        let result = stmt
            .query_row(params![collection, snapshot_id, report_type], |row| {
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

    /// Set a report for a delta
    pub fn set_delta_report(
        &self,
        collection: &str,
        from_snapshot: &str,
        to_snapshot: &str,
        report_type: &str,
        content: &Value,
    ) -> Result<()> {
        let now = chrono::Utc::now().timestamp();

        self.conn().execute(
            "INSERT INTO _delta_reports (collection, from_snapshot, to_snapshot, report_type, content, created_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)
             ON CONFLICT(collection, from_snapshot, to_snapshot, report_type) DO UPDATE SET
                content = excluded.content,
                created_at = excluded.created_at",
            params![collection, from_snapshot, to_snapshot, report_type, content.to_string(), now],
        )?;

        Ok(())
    }

    /// Get a report for a delta
    pub fn get_delta_report(
        &self,
        collection: &str,
        from_snapshot: &str,
        to_snapshot: &str,
        report_type: &str,
    ) -> Result<Option<Report>> {
        let mut stmt = self.conn().prepare(
            "SELECT content, created_at FROM _delta_reports
             WHERE collection = ?1 AND from_snapshot = ?2 AND to_snapshot = ?3 AND report_type = ?4",
        )?;

        let result = stmt
            .query_row(
                params![collection, from_snapshot, to_snapshot, report_type],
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
