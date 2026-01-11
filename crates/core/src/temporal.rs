//! Temporal features: Snapshots (point-in-time states) and Deltas (diffs)
//!
//! Snapshots represent the knowledge graph at points in time.
//! Deltas capture the semantic diffs between snapshots.
//!
//! Key concepts:
//! - **Snapshot (Brane)**: A point-in-time state of the knowledge graph
//! - **Delta (String)**: The diff between two snapshots
//! - **Ghost nodes**: Soft-deleted entities that remain queryable for context
//! - **Timeline**: The evolution history of a single entity

use crate::graph::{Edge, GraphNode, Subgraph};
use crate::search::{SearchHit, SearchOptions, SearchResult};
use crate::storage::Storage;
use crate::{Error, Result};
use rusqlite::params;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::{HashMap, HashSet, VecDeque};

/// A Snapshot represents the knowledge graph at a point in time
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Snapshot {
    pub id: String,
    pub parent_id: Option<String>,
    pub branch: String,
    /// Timestamp when the snapshot was created (auto-set)
    pub created_at: i64,
    /// User-specified timestamp for when the data was effective/valid
    /// Useful for importing historical snapshots where the import time differs from data validity
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub effective_at: Option<i64>,
    pub metadata: Option<Value>,
    /// Whether this snapshot is a materialization point (full snapshot, not just delta)
    #[serde(default)]
    pub is_materialized: bool,
}

/// Configuration for temporal features
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TemporalConfig {
    /// Number of snapshots between materialization points (default: 10)
    /// Set to 0 to disable automatic materialization (only initial snapshot is materialized)
    #[serde(default = "default_materialization_interval")]
    pub materialization_interval: usize,
}

fn default_materialization_interval() -> usize {
    10
}

impl Default for TemporalConfig {
    fn default() -> Self {
        Self {
            materialization_interval: default_materialization_interval(),
        }
    }
}

/// Options for creating a new snapshot
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct CommitSnapshotOptions {
    pub name: Option<String>,
    pub description: Option<String>,
    pub metadata: Option<Value>,
    /// User-specified timestamp for when the data was effective/valid (Unix timestamp in seconds)
    /// If not provided, the snapshot will only have `created_at` (auto-set to current time)
    /// Useful for importing historical data where the import time differs from when the data was valid
    pub effective_at: Option<i64>,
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

/// A ghost node represents a deleted entity that remains queryable for context
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GhostNode {
    pub doc_id: String,
    pub deleted_at_snapshot: String,
    pub deleted_at_timestamp: i64,
    pub last_data: Value,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub node_type: Option<String>,
}

/// State of a node at a specific snapshot
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SnapshotNodeState {
    pub snapshot_id: String,
    pub timestamp: i64,
    pub node_states: HashMap<String, String>, // doc_id -> "created" | "active" | "modified" | "deleted"
}

/// A temporal subgraph includes history and ghost nodes
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TemporalSubgraph {
    /// Current state nodes
    pub nodes: Vec<GraphNode>,
    /// Current state edges
    pub edges: Vec<Edge>,
    /// Snapshot timeline with node states
    pub snapshots: Vec<SnapshotNodeState>,
    /// Changes between snapshots
    pub deltas: Vec<DeltaSummaryEntry>,
    /// Deleted entities still relevant to query
    pub ghosts: Vec<GhostNode>,
}

/// Summary entry for a delta in temporal subgraph
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeltaSummaryEntry {
    pub from_snapshot: String,
    pub to_snapshot: String,
    pub timestamp: i64,
    pub changes: Vec<DeltaChange>,
}

/// Options for temporal graph expansion
#[derive(Debug, Clone, Default)]
pub struct ExpandWithHistoryOptions {
    pub depth: usize,
    pub edge_types: Option<Vec<String>>,
    pub max_nodes: Option<usize>,
    /// Snapshot range: None = all, Some((from, to)) = specific range
    pub snapshot_range: Option<(String, String)>,
    /// Include ghost (deleted) nodes
    pub include_ghosts: bool,
    /// Include delta details
    pub include_deltas: bool,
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
        self.enable_temporal_with_config(collection, &TemporalConfig::default())
    }

    /// Enable temporal features for a collection with custom configuration
    ///
    /// This creates an initial snapshot of the current state.
    /// After enabling, changes can be tracked via `commit_snapshot()`.
    pub fn enable_temporal_with_config(
        &self,
        collection: &str,
        config: &TemporalConfig,
    ) -> Result<()> {
        // Check if collection exists
        let mut stmt = self
            .conn()
            .prepare("SELECT schema FROM _collections WHERE name = ?1")?;

        let schema_str: String = stmt
            .query_row(params![collection], |row| row.get(0))
            .map_err(|_| Error::NotFound(format!("Collection '{}' not found", collection)))?;

        let mut schema: Value = serde_json::from_str(&schema_str)?;

        // Update schema with temporal_enabled flag and configuration
        if let Value::Object(ref mut map) = schema {
            map.insert("temporal_enabled".to_string(), Value::Bool(true));
            map.insert(
                "materialization_interval".to_string(),
                Value::Number(serde_json::Number::from(config.materialization_interval)),
            );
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

    /// Get the temporal configuration for a collection
    pub fn get_temporal_config(&self, collection: &str) -> Result<TemporalConfig> {
        let mut stmt = self
            .conn()
            .prepare("SELECT schema FROM _collections WHERE name = ?1")?;

        let schema_str: String = stmt
            .query_row(params![collection], |row| row.get(0))
            .map_err(|_| Error::NotFound(format!("Collection '{}' not found", collection)))?;

        let schema: Value = serde_json::from_str(&schema_str)?;

        let interval = schema
            .get("materialization_interval")
            .and_then(|v| v.as_u64())
            .unwrap_or(10) as usize;

        Ok(TemporalConfig {
            materialization_interval: interval,
        })
    }

    /// Update the temporal configuration for a collection
    pub fn set_temporal_config(&self, collection: &str, config: &TemporalConfig) -> Result<()> {
        if !self.has_temporal(collection)? {
            return Err(Error::InvalidSchema(format!(
                "Temporal features not enabled for collection '{}'. Call enable_temporal() first.",
                collection
            )));
        }

        let mut stmt = self
            .conn()
            .prepare("SELECT schema FROM _collections WHERE name = ?1")?;

        let schema_str: String = stmt
            .query_row(params![collection], |row| row.get(0))
            .map_err(|_| Error::NotFound(format!("Collection '{}' not found", collection)))?;

        let mut schema: Value = serde_json::from_str(&schema_str)?;

        if let Value::Object(ref mut map) = schema {
            map.insert(
                "materialization_interval".to_string(),
                Value::Number(serde_json::Number::from(config.materialization_interval)),
            );
        }

        let now = chrono::Utc::now().timestamp();
        self.conn().execute(
            "UPDATE _collections SET schema = ?1, updated_at = ?2 WHERE name = ?3",
            params![schema.to_string(), now, collection],
        )?;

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

        // Create the snapshot record (initial snapshot is always materialized)
        self.conn().execute(
            "INSERT INTO _snapshots (collection, snapshot_id, parent_id, branch, created_at, effective_at, metadata, is_materialized)
             VALUES (?1, ?2, NULL, 'main', ?3, NULL, ?4, 1)",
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

        // Get temporal config to check materialization interval
        let config = self.get_temporal_config(collection)?;

        // Get the current HEAD snapshot
        let parent_snapshot = self.get_head_snapshot(collection)?;
        let parent_id = parent_snapshot.id.clone();

        // Determine if this should be a materialization point
        let should_materialize = if config.materialization_interval == 0 {
            false // Materialization disabled
        } else {
            // Count snapshots since last materialization point
            let count = self.count_snapshots_since_last_materialization(collection)?;
            count >= config.materialization_interval
        };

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

        // Create the snapshot record with materialization flag
        self.conn().execute(
            "INSERT INTO _snapshots (collection, snapshot_id, parent_id, branch, created_at, effective_at, metadata, is_materialized)
             VALUES (?1, ?2, ?3, 'main', ?4, ?5, ?6, ?7)",
            params![
                collection,
                snapshot_id,
                parent_id,
                now,
                options.effective_at,
                metadata.to_string(),
                if should_materialize { 1 } else { 0 }
            ],
        )?;

        // Compute and store the delta between parent and current state
        self.compute_delta(collection, &parent_id, &snapshot_id)?;

        // Snapshot documents based on whether this is a materialization point
        if should_materialize {
            // Full materialization: store ALL documents
            self.materialize_full_snapshot(collection, &snapshot_id)?;
        } else {
            // Delta only: store only changed documents (copy-on-write)
            self.snapshot_changed_documents(collection, &parent_id, &snapshot_id)?;
        }

        // OPTIMIZATION: Invalidate snapshot chain cache since we created a new snapshot
        self.cache().invalidate_collection_chains(collection);

        Ok(snapshot_id)
    }

    /// Count the number of snapshots since the last materialization point
    ///
    /// Walks up the snapshot chain from HEAD to find the last materialization point,
    /// counting how many non-materialized snapshots exist in between.
    fn count_snapshots_since_last_materialization(&self, collection: &str) -> Result<usize> {
        let head = self.get_head_snapshot(collection)?;

        // If HEAD is already materialized, return 0
        if head.is_materialized {
            return Ok(0);
        }

        let mut count = 1; // Count HEAD itself
        let mut current_parent = head.parent_id;

        while let Some(ref parent_id) = current_parent {
            // Get parent snapshot info
            let result: Option<(i64, Option<String>)> = self
                .conn()
                .query_row(
                    "SELECT is_materialized, parent_id FROM _snapshots WHERE collection = ?1 AND snapshot_id = ?2",
                    params![collection, parent_id],
                    |row| Ok((row.get(0)?, row.get(1)?)),
                )
                .ok();

            match result {
                Some((is_materialized, parent)) => {
                    if is_materialized == 1 {
                        // Found a materialization point, stop counting
                        break;
                    }
                    count += 1;
                    current_parent = parent;
                }
                None => break,
            }
        }

        Ok(count)
    }

    /// Create a full materialization snapshot (store all current documents)
    fn materialize_full_snapshot(&self, collection: &str, snapshot_id: &str) -> Result<()> {
        // Store ALL current documents
        self.conn().execute(
            "INSERT INTO _document_states (collection, snapshot_id, doc_id, state, data)
             SELECT collection, ?1, id, 'active', data
             FROM _documents WHERE collection = ?2",
            params![snapshot_id, collection],
        )?;

        // Store ALL current edges
        self.conn().execute(
            "INSERT INTO _edge_states (collection, snapshot_id, source, target, edge_type, state)
             SELECT collection, ?1, source, target, edge_type, 'active'
             FROM _edges WHERE collection = ?2",
            params![snapshot_id, collection],
        )?;

        Ok(())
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

        // Get parent snapshot state by walking the chain (not just direct entries)
        // This is critical for delta-based snapshots where unchanged docs aren't stored per-snapshot
        let parent_docs = self.resolve_all_documents_at_snapshot(collection, parent_snapshot_id)?;
        let parent_doc_ids: HashSet<String> = parent_docs.keys().cloned().collect();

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

        // Get parent edges by walking the chain (not just direct entries)
        // This is critical for delta-based snapshots where unchanged edges aren't stored per-snapshot
        let parent_edges_vec = self.get_edges_at_snapshot(collection, parent_snapshot_id)?;
        let parent_edges: HashSet<(String, String, String)> = parent_edges_vec
            .into_iter()
            .map(|e| (e.source, e.target, e.edge_type))
            .collect();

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
        // Get documents in from_snapshot by walking the snapshot chain
        // This properly handles delta-only storage where unchanged docs aren't stored per-snapshot
        let from_docs = self.resolve_all_documents_at_snapshot(collection, from_snapshot)?;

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

        // Modified documents - only record if there are meaningful (non-metadata) changes
        for doc_id in from_ids.intersection(&to_ids) {
            let old_data = from_docs.get(doc_id);
            let new_data = to_docs.get(doc_id);

            if old_data != new_data {
                let field_changes = self.compute_field_changes(old_data, new_data);
                // Skip if only metadata fields changed (field_changes will be None)
                if field_changes.is_some() {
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
        }

        Ok(())
    }

    /// Compute field-level changes between two documents
    /// Ignores metadata fields that don't represent meaningful content changes
    fn compute_field_changes(
        &self,
        old_data: Option<&Value>,
        new_data: Option<&Value>,
    ) -> Option<Value> {
        let old = old_data?;
        let new = new_data?;

        let old_obj = old.as_object()?;
        let new_obj = new.as_object()?;

        // Metadata fields to ignore when computing meaningful changes
        let metadata_fields = [
            "line_start", "line_end", "lines",
            "updated_at", "created_at",
            "_updated_at", "_created_at"
        ];

        let mut changes = serde_json::Map::new();

        // Check all fields in old
        for (key, old_val) in old_obj {
            // Skip metadata fields
            if metadata_fields.contains(&key.as_str()) {
                continue;
            }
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
            // Skip metadata fields
            if metadata_fields.contains(&key.as_str()) {
                continue;
            }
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
    /// NOTE: This only returns documents explicitly stored in _document_states for this snapshot.
    /// For delta-only storage, use resolve_all_documents_at_snapshot instead.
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

    /// Resolve all documents at a specific snapshot by walking the snapshot chain.
    /// This properly handles delta-only storage where unchanged documents
    /// aren't stored per-snapshot.
    fn resolve_all_documents_at_snapshot(
        &self,
        collection: &str,
        snapshot_id: &str,
    ) -> Result<HashMap<String, Value>> {
        // Get the snapshot chain (from target snapshot back to materialization point or root)
        let chain = self.get_snapshot_chain(collection, snapshot_id)?;

        if chain.is_empty() {
            return Ok(HashMap::new());
        }

        // Build IN clause for all snapshots in the chain
        let placeholders: String = (0..chain.len())
            .map(|i| format!("?{}", i + 2))
            .collect::<Vec<_>>()
            .join(",");

        // Get all document states across the chain in one query
        let sql = format!(
            "SELECT doc_id, snapshot_id, state, data FROM _document_states
             WHERE collection = ?1 AND snapshot_id IN ({})",
            placeholders
        );

        let mut all_params: Vec<String> = vec![collection.to_string()];
        all_params.extend(chain.iter().cloned());

        let mut stmt = self.conn().prepare(&sql)?;
        let mut rows = stmt.query(rusqlite::params_from_iter(all_params.iter()))?;

        // Collect all states grouped by doc_id
        let mut doc_states: HashMap<String, Vec<(usize, String, Option<String>)>> = HashMap::new();
        while let Some(row) = rows.next()? {
            let doc_id: String = row.get(0)?;
            let snap_id: String = row.get(1)?;
            let state: String = row.get(2)?;
            let data: Option<String> = row.get(3)?;

            // Find the position in chain (lower = more recent)
            let pos = chain.iter().position(|s| s == &snap_id).unwrap_or(usize::MAX);
            doc_states
                .entry(doc_id)
                .or_default()
                .push((pos, state, data));
        }

        // For each document, get the most recent state (lowest chain position)
        let mut docs: HashMap<String, Value> = HashMap::new();
        for (doc_id, mut states) in doc_states {
            // Sort by chain position (most recent first)
            states.sort_by_key(|(pos, _, _)| *pos);

            if let Some((_, state, data)) = states.first() {
                if state == "active" {
                    if let Some(data_str) = data {
                        if let Ok(val) = serde_json::from_str(data_str) {
                            docs.insert(doc_id, val);
                        }
                    }
                }
                // If state is "deleted", don't include in docs
            }
        }

        Ok(docs)
    }

    /// Get the HEAD (most recent) snapshot for a collection
    pub fn get_head_snapshot(&self, collection: &str) -> Result<Snapshot> {
        let mut stmt = self.conn().prepare(
            "SELECT snapshot_id, parent_id, branch, created_at, effective_at, metadata, is_materialized
             FROM _snapshots
             WHERE collection = ?1 AND branch = 'main'
             ORDER BY created_at DESC
             LIMIT 1",
        )?;

        let result = stmt.query_row(params![collection], |row| {
            let metadata_str: Option<String> = row.get(5)?;
            let is_materialized: i64 = row.get(6)?;
            Ok(Snapshot {
                id: row.get(0)?,
                parent_id: row.get(1)?,
                branch: row.get(2)?,
                created_at: row.get(3)?,
                effective_at: row.get(4)?,
                metadata: metadata_str.and_then(|s| serde_json::from_str(&s).ok()),
                is_materialized: is_materialized == 1,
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
            "SELECT snapshot_id, parent_id, branch, created_at, effective_at, metadata, is_materialized
             FROM _snapshots
             WHERE collection = ?1 AND snapshot_id = ?2",
        )?;

        let result = stmt.query_row(params![collection, snapshot_id], |row| {
            let metadata_str: Option<String> = row.get(5)?;
            let is_materialized: i64 = row.get(6)?;
            Ok(Snapshot {
                id: row.get(0)?,
                parent_id: row.get(1)?,
                branch: row.get(2)?,
                created_at: row.get(3)?,
                effective_at: row.get(4)?,
                metadata: metadata_str.and_then(|s| serde_json::from_str(&s).ok()),
                is_materialized: is_materialized == 1,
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
            "SELECT snapshot_id, parent_id, branch, created_at, effective_at, metadata, is_materialized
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
            let metadata_str: Option<String> = row.get(5)?;
            let is_materialized: i64 = row.get(6)?;
            snapshots.push(Snapshot {
                id: row.get(0)?,
                parent_id: row.get(1)?,
                branch: row.get(2)?,
                created_at: row.get(3)?,
                effective_at: row.get(4)?,
                metadata: metadata_str.and_then(|s| serde_json::from_str(&s).ok()),
                is_materialized: is_materialized == 1,
            });
        }

        Ok(snapshots)
    }

    // ==========================================
    // Point-in-time queries
    // ==========================================

    /// Get a document at a specific snapshot
    ///
    /// OPTIMIZATION: Uses recursive CTE to get snapshot chain in ONE query,
    /// then batched document state query. Reduces queries from O(chain_depth)
    /// to just 2 queries.
    pub fn get_document_at_snapshot(
        &self,
        collection: &str,
        doc_id: &str,
        snapshot_id: &str,
    ) -> Result<Option<Value>> {
        // OPTIMIZATION: Get the entire snapshot chain in ONE query using recursive CTE
        let chain = self.get_snapshot_chain(collection, snapshot_id)?;

        if chain.is_empty() {
            return Ok(None);
        }

        // Build IN clause for all snapshots in the chain
        let placeholders: String = (0..chain.len())
            .map(|i| format!("?{}", i + 3))
            .collect::<Vec<_>>()
            .join(",");

        // OPTIMIZATION: Query document state across ALL chain snapshots in ONE query
        let sql = format!(
            "SELECT snapshot_id, state, data FROM _document_states
             WHERE collection = ?1 AND doc_id = ?2 AND snapshot_id IN ({})",
            placeholders
        );

        let mut all_params: Vec<String> = vec![collection.to_string(), doc_id.to_string()];
        all_params.extend(chain.iter().cloned());

        let mut stmt = self.conn().prepare(&sql)?;
        let mut rows = stmt.query(rusqlite::params_from_iter(all_params.iter()))?;

        // Collect all states into a map
        let mut state_map: HashMap<String, (String, Option<String>)> = HashMap::new();
        while let Some(row) = rows.next()? {
            let snap_id: String = row.get(0)?;
            let state: String = row.get(1)?;
            let data: Option<String> = row.get(2)?;
            state_map.insert(snap_id, (state, data));
        }

        // Walk the chain from the target snapshot to find the first non-null state
        for snap_id in &chain {
            if let Some((state, data_str)) = state_map.get(snap_id) {
                if state == "deleted" {
                    return Ok(None);
                }
                if let Some(data_s) = data_str {
                    return Ok(Some(serde_json::from_str(data_s)?));
                }
            }
        }

        // Document doesn't exist at this snapshot
        Ok(None)
    }

    /// OPTIMIZATION: Get snapshot chain using recursive CTE with caching
    /// Returns the chain from snapshot_id up to the first materialization point (or root)
    /// Uses cache for repeated lookups, falls back to single database query
    fn get_snapshot_chain(&self, collection: &str, snapshot_id: &str) -> Result<Vec<String>> {
        // OPTIMIZATION: Check cache first
        if let Some(chain) = self.cache().get_snapshot_chain(collection, snapshot_id) {
            return Ok(chain);
        }

        // Cache miss - use recursive CTE to get entire chain in one query
        // Stops at materialization points since they have complete state
        let sql = r#"
            WITH RECURSIVE chain(snapshot_id, parent_id, depth, is_materialized) AS (
                SELECT snapshot_id, parent_id, 0, is_materialized
                FROM _snapshots
                WHERE collection = ?1 AND snapshot_id = ?2

                UNION ALL

                SELECT s.snapshot_id, s.parent_id, c.depth + 1, s.is_materialized
                FROM _snapshots s
                JOIN chain c ON s.snapshot_id = c.parent_id
                WHERE s.collection = ?1
                  AND c.depth < 100
                  AND c.is_materialized = 0
            )
            SELECT snapshot_id FROM chain ORDER BY depth
        "#;

        let mut stmt = self.conn().prepare(sql)?;
        let mut rows = stmt.query(params![collection, snapshot_id])?;

        let mut chain = Vec::new();
        while let Some(row) = rows.next()? {
            let snap_id: String = row.get(0)?;
            chain.push(snap_id);
        }

        // Cache the chain for future lookups
        self.cache()
            .cache_snapshot_chain(collection, snapshot_id, chain.clone());

        Ok(chain)
    }

    /// List all documents at a specific snapshot point in time
    ///
    /// This uses the optimized resolve_all_documents_at_snapshot which properly
    /// handles delta-only storage by walking the snapshot chain to materialization points.
    pub fn list_documents_at_snapshot(
        &self,
        collection: &str,
        snapshot_id: &str,
        limit: u32,
        offset: u32,
    ) -> Result<Vec<Value>> {
        // Use the optimized resolver that properly handles snapshot chains
        let all_docs = self.resolve_all_documents_at_snapshot(collection, snapshot_id)?;

        // If chain resolution returns empty, check if this is HEAD and fall back to live documents
        // This handles edge cases where the snapshot chain might not have all document states
        if all_docs.is_empty() {
            if let Ok(head) = self.get_head_snapshot(collection) {
                if head.id == snapshot_id {
                    // This is HEAD but chain resolution returned empty - use live documents
                    let mut stmt = self.conn().prepare(
                        "SELECT id, data FROM _documents WHERE collection = ?1 ORDER BY id LIMIT ?2 OFFSET ?3"
                    )?;
                    let mut rows = stmt.query(params![collection, limit, offset])?;
                    let mut documents = Vec::new();
                    while let Some(row) = rows.next()? {
                        let id: String = row.get(0)?;
                        let data: String = row.get(1)?;
                        if let Ok(mut doc) = serde_json::from_str::<Value>(&data) {
                            if let Value::Object(ref mut obj) = doc {
                                obj.insert("id".to_string(), Value::String(id));
                            }
                            documents.push(doc);
                        }
                    }
                    return Ok(documents);
                }
            }
        }

        // Sort by document ID for consistent ordering and pagination
        let mut sorted_ids: Vec<_> = all_docs.keys().cloned().collect();
        sorted_ids.sort();

        // Apply pagination and build result
        let documents: Vec<Value> = sorted_ids
            .into_iter()
            .skip(offset as usize)
            .take(limit as usize)
            .filter_map(|doc_id| {
                all_docs.get(&doc_id).map(|doc| {
                    if let Value::Object(mut obj) = doc.clone() {
                        obj.insert("id".to_string(), Value::String(doc_id));
                        Value::Object(obj)
                    } else {
                        doc.clone()
                    }
                })
            })
            .collect();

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

    /// List all reports for a snapshot
    pub fn list_snapshot_reports(
        &self,
        collection: &str,
        snapshot_id: &str,
    ) -> Result<Vec<Report>> {
        let mut stmt = self.conn().prepare(
            "SELECT report_type, content, created_at FROM _snapshot_reports
             WHERE collection = ?1 AND snapshot_id = ?2
             ORDER BY created_at DESC",
        )?;

        let mut reports = Vec::new();
        let mut rows = stmt.query(params![collection, snapshot_id])?;

        while let Some(row) = rows.next()? {
            let report_type: String = row.get(0)?;
            let content_str: String = row.get(1)?;
            let created_at: i64 = row.get(2)?;

            reports.push(Report {
                report_type,
                content: serde_json::from_str(&content_str)?,
                created_at,
            });
        }

        Ok(reports)
    }

    /// List all reports for a delta
    pub fn list_delta_reports(
        &self,
        collection: &str,
        from_snapshot: &str,
        to_snapshot: &str,
    ) -> Result<Vec<Report>> {
        let mut stmt = self.conn().prepare(
            "SELECT report_type, content, created_at FROM _delta_reports
             WHERE collection = ?1 AND from_snapshot = ?2 AND to_snapshot = ?3
             ORDER BY created_at DESC",
        )?;

        let mut reports = Vec::new();
        let mut rows = stmt.query(params![collection, from_snapshot, to_snapshot])?;

        while let Some(row) = rows.next()? {
            let report_type: String = row.get(0)?;
            let content_str: String = row.get(1)?;
            let created_at: i64 = row.get(2)?;

            reports.push(Report {
                report_type,
                content: serde_json::from_str(&content_str)?,
                created_at,
            });
        }

        Ok(reports)
    }

    // ==========================================
    // Advanced temporal queries
    // ==========================================

    /// Get the snapshot that was active at a specific timestamp
    ///
    /// Returns the most recent snapshot created before or at the given timestamp.
    /// If snapshots have `effective_at` set, uses that for ordering; otherwise uses `created_at`.
    pub fn get_snapshot_at_time(&self, collection: &str, timestamp: i64) -> Result<Snapshot> {
        let mut stmt = self.conn().prepare(
            "SELECT snapshot_id, parent_id, branch, created_at, effective_at, metadata, is_materialized
             FROM _snapshots
             WHERE collection = ?1 AND COALESCE(effective_at, created_at) <= ?2
             ORDER BY COALESCE(effective_at, created_at) DESC
             LIMIT 1",
        )?;

        let result = stmt.query_row(params![collection, timestamp], |row| {
            let metadata_str: Option<String> = row.get(5)?;
            let is_materialized: i64 = row.get(6)?;
            Ok(Snapshot {
                id: row.get(0)?,
                parent_id: row.get(1)?,
                branch: row.get(2)?,
                created_at: row.get(3)?,
                effective_at: row.get(4)?,
                metadata: metadata_str.and_then(|s| serde_json::from_str(&s).ok()),
                is_materialized: is_materialized == 1,
            })
        });

        result.map_err(|_| {
            Error::NotFound(format!(
                "No snapshot found for collection '{}' at or before timestamp {}",
                collection, timestamp
            ))
        })
    }

    /// Search documents at a specific snapshot point in time
    ///
    /// This searches the current FTS index but filters results to only include
    /// documents that existed at the specified snapshot.
    pub fn search_at_snapshot(
        &self,
        collection: &str,
        query: &str,
        snapshot_id: &str,
        options: &SearchOptions,
    ) -> Result<SearchResult> {
        let start = std::time::Instant::now();

        // First, do a regular search
        let current_results = self.search(collection, query, options)?;

        // Get the set of documents that existed at the target snapshot
        let snapshot_docs = self.get_document_ids_at_snapshot(collection, snapshot_id)?;

        // Filter results to only include documents that existed at the snapshot
        let mut filtered_hits: Vec<SearchHit> = Vec::new();

        for hit in current_results.hits {
            if snapshot_docs.contains(&hit.id) {
                // Get the document data as it was at the snapshot
                if let Some(snapshot_data) =
                    self.get_document_at_snapshot(collection, &hit.id, snapshot_id)?
                {
                    filtered_hits.push(SearchHit {
                        id: hit.id,
                        score: hit.score,
                        document: snapshot_data,
                        pagerank: hit.pagerank,
                    });
                }
            }
        }

        let found = filtered_hits.len();
        let search_time_ms = start.elapsed().as_millis() as u64;

        Ok(SearchResult {
            found,
            hits: filtered_hits,
            search_time_ms,
        })
    }

    /// Get all document IDs that existed at a specific snapshot
    ///
    /// OPTIMIZATION: Uses batched query with snapshot chain from recursive CTE
    /// Reduces queries from O(chain_depth) to just 2 queries.
    fn get_document_ids_at_snapshot(
        &self,
        collection: &str,
        snapshot_id: &str,
    ) -> Result<HashSet<String>> {
        // OPTIMIZATION: Get the entire snapshot chain in ONE query using recursive CTE
        let chain = self.get_snapshot_chain(collection, snapshot_id)?;

        if chain.is_empty() {
            return Ok(HashSet::new());
        }

        // Build IN clause for all snapshots in the chain
        let placeholders: String = (0..chain.len())
            .map(|i| format!("?{}", i + 2))
            .collect::<Vec<_>>()
            .join(",");

        // OPTIMIZATION: Query all document states across the chain in ONE query
        let sql = format!(
            "SELECT snapshot_id, doc_id, state FROM _document_states
             WHERE collection = ?1 AND snapshot_id IN ({})",
            placeholders
        );

        let mut all_params: Vec<String> = vec![collection.to_string()];
        all_params.extend(chain.iter().cloned());

        let mut stmt = self.conn().prepare(&sql)?;
        let mut rows = stmt.query(rusqlite::params_from_iter(all_params.iter()))?;

        // Collect all states grouped by snapshot
        let mut snapshot_states: HashMap<String, Vec<(String, String)>> = HashMap::new();
        while let Some(row) = rows.next()? {
            let snap_id: String = row.get(0)?;
            let doc_id: String = row.get(1)?;
            let state: String = row.get(2)?;
            snapshot_states
                .entry(snap_id)
                .or_default()
                .push((doc_id, state));
        }

        // Process states in chain order (most recent first)
        let mut doc_ids = HashSet::new();
        let mut deleted_ids = HashSet::new();

        for snap_id in &chain {
            if let Some(states) = snapshot_states.get(snap_id) {
                for (doc_id, state) in states {
                    // Only process if we haven't seen this doc yet
                    if !doc_ids.contains(doc_id) && !deleted_ids.contains(doc_id) {
                        if state == "deleted" {
                            deleted_ids.insert(doc_id.clone());
                        } else {
                            doc_ids.insert(doc_id.clone());
                        }
                    }
                }
            }
        }

        Ok(doc_ids)
    }

    /// Get edges that existed at a specific snapshot
    ///
    /// OPTIMIZATION: Uses batched query with snapshot chain from recursive CTE
    /// Reduces queries from O(chain_depth) to just 2 queries.
    fn get_edges_at_snapshot(&self, collection: &str, snapshot_id: &str) -> Result<Vec<Edge>> {
        // OPTIMIZATION: Get the entire snapshot chain in ONE query using recursive CTE
        let chain = self.get_snapshot_chain(collection, snapshot_id)?;

        if chain.is_empty() {
            return Ok(Vec::new());
        }

        // Build IN clause for all snapshots in the chain
        let placeholders: String = (0..chain.len())
            .map(|i| format!("?{}", i + 2))
            .collect::<Vec<_>>()
            .join(",");

        // OPTIMIZATION: Query all edge states across the chain in ONE query
        let sql = format!(
            "SELECT snapshot_id, source, target, edge_type, state FROM _edge_states
             WHERE collection = ?1 AND snapshot_id IN ({})",
            placeholders
        );

        let mut all_params: Vec<String> = vec![collection.to_string()];
        all_params.extend(chain.iter().cloned());

        let mut stmt = self.conn().prepare(&sql)?;
        let mut rows = stmt.query(rusqlite::params_from_iter(all_params.iter()))?;

        // Collect all states grouped by snapshot
        let mut snapshot_states: HashMap<String, Vec<(String, String, String, String)>> =
            HashMap::new();
        while let Some(row) = rows.next()? {
            let snap_id: String = row.get(0)?;
            let source: String = row.get(1)?;
            let target: String = row.get(2)?;
            let edge_type: String = row.get(3)?;
            let state: String = row.get(4)?;
            snapshot_states
                .entry(snap_id)
                .or_default()
                .push((source, target, edge_type, state));
        }

        // Process states in chain order (most recent first)
        let mut edges_map: HashMap<(String, String, String), bool> = HashMap::new();

        for snap_id in &chain {
            if let Some(states) = snapshot_states.get(snap_id) {
                for (source, target, edge_type, state) in states {
                    let key = (source.clone(), target.clone(), edge_type.clone());
                    // Only process if we haven't seen this edge yet
                    edges_map.entry(key).or_insert(state == "active");
                }
            }
        }

        // Convert to Edge objects
        let edges: Vec<Edge> = edges_map
            .into_iter()
            .filter(|(_, active)| *active)
            .map(|((source, target, edge_type), _)| Edge {
                source,
                target,
                edge_type,
            })
            .collect();

        Ok(edges)
    }

    /// Expand graph from seed nodes at a specific snapshot point in time
    ///
    /// This performs BFS traversal using the graph state as it was at the snapshot.
    pub fn expand_at_snapshot(
        &self,
        collection: &str,
        seed_ids: &[String],
        snapshot_id: &str,
        depth: usize,
        edge_types: Option<&[String]>,
        max_nodes: Option<usize>,
    ) -> Result<Subgraph> {
        let max_nodes = max_nodes.unwrap_or(500);

        // Get all documents and edges at the snapshot
        let doc_ids = self.get_document_ids_at_snapshot(collection, snapshot_id)?;
        let all_edges = self.get_edges_at_snapshot(collection, snapshot_id)?;

        // Build adjacency lists
        let mut outbound: HashMap<String, Vec<Edge>> = HashMap::new();
        let mut inbound: HashMap<String, Vec<Edge>> = HashMap::new();

        for edge in &all_edges {
            // Filter by edge types if specified
            if let Some(types) = edge_types {
                if !types.contains(&edge.edge_type) {
                    continue;
                }
            }

            outbound
                .entry(edge.source.clone())
                .or_default()
                .push(edge.clone());
            inbound
                .entry(edge.target.clone())
                .or_default()
                .push(edge.clone());
        }

        // BFS traversal
        let mut visited: HashSet<String> = HashSet::new();
        let mut node_depths: HashMap<String, usize> = HashMap::new();
        let mut result_edges: Vec<Edge> = Vec::new();
        let mut queue: VecDeque<(String, usize)> = VecDeque::new();

        // Initialize with seeds that exist at the snapshot
        for id in seed_ids {
            if doc_ids.contains(id) && visited.insert(id.clone()) {
                node_depths.insert(id.clone(), 0);
                queue.push_back((id.clone(), 0));
            }
        }

        while let Some((node_id, current_depth)) = queue.pop_front() {
            if current_depth >= depth {
                continue;
            }

            // Process outbound edges
            if let Some(edges) = outbound.get(&node_id) {
                for edge in edges {
                    if doc_ids.contains(&edge.target) {
                        let target_visited = visited.contains(&edge.target);
                        if target_visited {
                            result_edges.push(edge.clone());
                        } else if visited.len() < max_nodes {
                            result_edges.push(edge.clone());
                            visited.insert(edge.target.clone());
                            node_depths.insert(edge.target.clone(), current_depth + 1);
                            queue.push_back((edge.target.clone(), current_depth + 1));
                        }
                    }
                }
            }

            // Process inbound edges
            if let Some(edges) = inbound.get(&node_id) {
                for edge in edges {
                    if doc_ids.contains(&edge.source) {
                        let source_visited = visited.contains(&edge.source);
                        if source_visited {
                            result_edges.push(edge.clone());
                        } else if visited.len() < max_nodes {
                            result_edges.push(edge.clone());
                            visited.insert(edge.source.clone());
                            node_depths.insert(edge.source.clone(), current_depth + 1);
                            queue.push_back((edge.source.clone(), current_depth + 1));
                        }
                    }
                }
            }
        }

        // Hydrate nodes with document data at snapshot
        let mut nodes = Vec::new();
        for node_id in &visited {
            let doc_data = self.get_document_at_snapshot(collection, node_id, snapshot_id)?;
            let node_type = doc_data.as_ref().and_then(|d| {
                d.get("type")
                    .and_then(|v| v.as_str())
                    .map(|s| s.to_string())
            });

            nodes.push(GraphNode {
                id: node_id.clone(),
                node_type,
                document: doc_data,
                _depth: node_depths.get(node_id).copied(),
                _is_hit: Some(seed_ids.contains(node_id)),
            });
        }

        Ok(Subgraph {
            nodes,
            edges: result_edges,
        })
    }

    /// Get the first appearance (registration) date for multiple documents
    ///
    /// Returns a map of doc_id -> first effective_at timestamp.
    /// This is useful for finding when documents were first created/registered.
    pub fn get_first_appearance_dates(
        &self,
        collection: &str,
        doc_ids: &[String],
    ) -> Result<HashMap<String, i64>> {
        if doc_ids.is_empty() {
            return Ok(HashMap::new());
        }

        // Build placeholders for IN clause
        let placeholders: String = (0..doc_ids.len())
            .map(|i| format!("?{}", i + 2))
            .collect::<Vec<_>>()
            .join(",");

        // Query to find the first snapshot (by effective_at) where each document appeared
        let sql = format!(
            "SELECT ds.doc_id, MIN(COALESCE(s.effective_at, s.created_at)) as first_date
             FROM _document_states ds
             JOIN _snapshots s ON ds.collection = s.collection AND ds.snapshot_id = s.snapshot_id
             WHERE ds.collection = ?1 AND ds.doc_id IN ({}) AND ds.state = 'active'
             GROUP BY ds.doc_id",
            placeholders
        );

        let mut stmt = self.conn().prepare(&sql)?;

        // Bind collection and all doc_ids
        let mut params_vec: Vec<Box<dyn rusqlite::ToSql>> = Vec::new();
        params_vec.push(Box::new(collection.to_string()));
        for id in doc_ids {
            params_vec.push(Box::new(id.clone()));
        }

        let params_refs: Vec<&dyn rusqlite::ToSql> = params_vec.iter().map(|b| b.as_ref()).collect();
        let mut rows = stmt.query(params_refs.as_slice())?;

        let mut result = HashMap::new();
        while let Some(row) = rows.next()? {
            let doc_id: String = row.get(0)?;
            let first_date: i64 = row.get(1)?;
            result.insert(doc_id, first_date);
        }

        Ok(result)
    }

    // ==========================================
    // Ghost node operations
    // ==========================================

    /// Get all ghost (deleted) nodes in a collection
    ///
    /// Ghost nodes are entities that were deleted but remain queryable for context.
    pub fn get_ghost_nodes(&self, collection: &str) -> Result<Vec<GhostNode>> {
        let mut ghosts = Vec::new();

        // Find all documents that are currently deleted (have a 'deleted' state in the latest snapshot)
        let head = self.get_head_snapshot(collection)?;

        // Get documents marked as deleted in any snapshot
        let mut stmt = self.conn().prepare(
            "SELECT DISTINCT ds.doc_id, ds.snapshot_id, s.created_at
             FROM _document_states ds
             JOIN _snapshots s ON ds.collection = s.collection AND ds.snapshot_id = s.snapshot_id
             WHERE ds.collection = ?1 AND ds.state = 'deleted'
             ORDER BY s.created_at DESC",
        )?;

        let mut rows = stmt.query(params![collection])?;
        let mut processed_ids: HashSet<String> = HashSet::new();

        while let Some(row) = rows.next()? {
            let doc_id: String = row.get(0)?;
            let deleted_at_snapshot: String = row.get(1)?;
            let deleted_at_timestamp: i64 = row.get(2)?;

            // Skip if already processed (we want the most recent deletion)
            if processed_ids.contains(&doc_id) {
                continue;
            }

            // Check if the document is currently deleted (not recreated)
            if self
                .get_document_at_snapshot(collection, &doc_id, &head.id)?
                .is_some()
            {
                continue; // Document exists in HEAD, not a ghost
            }

            // Get the last known data before deletion
            if let Some(last_data) =
                self.get_last_known_data(collection, &doc_id, &deleted_at_snapshot)?
            {
                let node_type = last_data
                    .get("type")
                    .and_then(|v| v.as_str())
                    .map(|s| s.to_string());

                ghosts.push(GhostNode {
                    doc_id: doc_id.clone(),
                    deleted_at_snapshot,
                    deleted_at_timestamp,
                    last_data,
                    node_type,
                });
            }

            processed_ids.insert(doc_id);
        }

        Ok(ghosts)
    }

    /// Get the last known data for a document before it was deleted
    fn get_last_known_data(
        &self,
        collection: &str,
        doc_id: &str,
        deleted_at_snapshot: &str,
    ) -> Result<Option<Value>> {
        // Get the parent of the deletion snapshot
        let parent_id: Option<String> = self
            .conn()
            .query_row(
                "SELECT parent_id FROM _snapshots WHERE collection = ?1 AND snapshot_id = ?2",
                params![collection, deleted_at_snapshot],
                |row| row.get(0),
            )
            .ok()
            .flatten();

        if let Some(parent) = parent_id {
            self.get_document_at_snapshot(collection, doc_id, &parent)
        } else {
            Ok(None)
        }
    }

    /// Get ghost nodes that are related to the given seed nodes
    ///
    /// Returns deleted entities that had edges to/from the seed nodes.
    pub fn get_related_ghosts(
        &self,
        collection: &str,
        seed_ids: &[String],
    ) -> Result<Vec<GhostNode>> {
        let all_ghosts = self.get_ghost_nodes(collection)?;

        // Get all edges across all snapshots to find relationships
        let mut related_ghost_ids: HashSet<String> = HashSet::new();

        // Check edge history for relationships with seeds
        let mut stmt = self.conn().prepare(
            "SELECT DISTINCT source, target FROM _edge_states
             WHERE collection = ?1 AND state = 'active'",
        )?;

        let mut rows = stmt.query(params![collection])?;

        while let Some(row) = rows.next()? {
            let source: String = row.get(0)?;
            let target: String = row.get(1)?;

            // Check if this edge connects to any seed
            if seed_ids.contains(&source) || seed_ids.contains(&target) {
                // Check if either endpoint is a ghost
                for ghost in &all_ghosts {
                    if ghost.doc_id == source || ghost.doc_id == target {
                        related_ghost_ids.insert(ghost.doc_id.clone());
                    }
                }
            }
        }

        // Filter ghosts to only related ones
        let related_ghosts: Vec<GhostNode> = all_ghosts
            .into_iter()
            .filter(|g| related_ghost_ids.contains(&g.doc_id))
            .collect();

        Ok(related_ghosts)
    }

    // ==========================================
    // Temporal graph expansion with history
    // ==========================================

    /// Expand graph from seed nodes with full temporal history
    ///
    /// This returns not just the current graph state, but also:
    /// - The evolution of nodes across snapshots
    /// - Deltas showing what changed between snapshots
    /// - Ghost nodes that were deleted but are relevant to the query
    pub fn expand_with_history(
        &self,
        collection: &str,
        seed_ids: &[String],
        options: &ExpandWithHistoryOptions,
    ) -> Result<TemporalSubgraph> {
        // First, do a regular expansion to get current state
        let current_subgraph = self.expand(
            collection,
            seed_ids,
            &crate::graph::ExpandOptions {
                depth: options.depth,
                edge_types: options.edge_types.clone(),
                max_nodes: options.max_nodes,
            },
        )?;

        // Get all relevant node IDs
        let node_ids: Vec<String> = current_subgraph
            .nodes
            .iter()
            .map(|n| n.id.clone())
            .collect();

        // Get ghost nodes if requested
        let ghosts = if options.include_ghosts {
            self.get_related_ghosts(collection, seed_ids)?
        } else {
            Vec::new()
        };

        // Add ghost IDs to the set of nodes to track
        let mut all_node_ids: HashSet<String> = node_ids.iter().cloned().collect();
        for ghost in &ghosts {
            all_node_ids.insert(ghost.doc_id.clone());
        }

        // Get snapshots in range
        let snapshots = self.get_snapshots_in_range(collection, &options.snapshot_range)?;

        // Build snapshot states for relevant nodes
        let mut snapshot_states: Vec<SnapshotNodeState> = Vec::new();

        for snapshot in &snapshots {
            let mut node_states: HashMap<String, String> = HashMap::new();

            for node_id in &all_node_ids {
                let state = self.get_node_state_at_snapshot(collection, node_id, &snapshot.id)?;
                if let Some(s) = state {
                    node_states.insert(node_id.clone(), s);
                }
            }

            snapshot_states.push(SnapshotNodeState {
                snapshot_id: snapshot.id.clone(),
                timestamp: snapshot.created_at,
                node_states,
            });
        }

        // Get deltas if requested
        let deltas = if options.include_deltas && snapshots.len() > 1 {
            self.get_deltas_for_nodes(collection, &snapshots, &all_node_ids)?
        } else {
            Vec::new()
        };

        Ok(TemporalSubgraph {
            nodes: current_subgraph.nodes,
            edges: current_subgraph.edges,
            snapshots: snapshot_states,
            deltas,
            ghosts,
        })
    }

    /// Get snapshots within the specified range
    fn get_snapshots_in_range(
        &self,
        collection: &str,
        range: &Option<(String, String)>,
    ) -> Result<Vec<Snapshot>> {
        if let Some((from, to)) = range {
            // Get snapshots between the two IDs
            let from_snapshot = self.get_snapshot(collection, from)?;
            let to_snapshot = self.get_snapshot(collection, to)?;

            let mut stmt = self.conn().prepare(
                "SELECT snapshot_id, parent_id, branch, created_at, effective_at, metadata, is_materialized
                 FROM _snapshots
                 WHERE collection = ?1 AND created_at >= ?2 AND created_at <= ?3
                 ORDER BY created_at ASC",
            )?;

            let mut snapshots = Vec::new();
            let mut rows = stmt.query(params![
                collection,
                from_snapshot.created_at,
                to_snapshot.created_at
            ])?;

            while let Some(row) = rows.next()? {
                let metadata_str: Option<String> = row.get(5)?;
                let is_materialized: i64 = row.get(6)?;
                snapshots.push(Snapshot {
                    id: row.get(0)?,
                    parent_id: row.get(1)?,
                    branch: row.get(2)?,
                    created_at: row.get(3)?,
                    effective_at: row.get(4)?,
                    metadata: metadata_str.and_then(|s| serde_json::from_str(&s).ok()),
                    is_materialized: is_materialized == 1,
                });
            }

            Ok(snapshots)
        } else {
            // Get all snapshots
            self.list_snapshots(collection, None, 1000, 0)
        }
    }

    /// Get the state of a node at a specific snapshot
    fn get_node_state_at_snapshot(
        &self,
        collection: &str,
        doc_id: &str,
        snapshot_id: &str,
    ) -> Result<Option<String>> {
        // Walk up the snapshot chain to find the node's state
        let mut current_snapshot = Some(snapshot_id.to_string());

        while let Some(ref snapshot) = current_snapshot {
            let result: Option<String> = self
                .conn()
                .query_row(
                    "SELECT state FROM _document_states
                     WHERE collection = ?1 AND snapshot_id = ?2 AND doc_id = ?3",
                    params![collection, snapshot, doc_id],
                    |row| row.get(0),
                )
                .ok();

            if let Some(state) = result {
                if state == "deleted" {
                    return Ok(Some("deleted".to_string()));
                }
                // Check if this is the first appearance (created) or modification
                let parent: Option<String> = self
                    .conn()
                    .query_row(
                        "SELECT parent_id FROM _snapshots WHERE collection = ?1 AND snapshot_id = ?2",
                        params![collection, snapshot],
                        |row| row.get(0),
                    )
                    .ok()
                    .flatten();

                if parent.is_none() {
                    return Ok(Some("created".to_string()));
                }

                // Check if it existed in parent
                if let Some(ref p) = parent {
                    let existed_in_parent = self
                        .get_node_state_at_snapshot(collection, doc_id, p)?
                        .is_some();
                    if !existed_in_parent {
                        return Ok(Some("created".to_string()));
                    }
                }

                return Ok(Some("active".to_string()));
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

        Ok(None)
    }

    /// Get deltas for specific nodes across snapshots
    fn get_deltas_for_nodes(
        &self,
        collection: &str,
        snapshots: &[Snapshot],
        node_ids: &HashSet<String>,
    ) -> Result<Vec<DeltaSummaryEntry>> {
        let mut deltas = Vec::new();

        for i in 1..snapshots.len() {
            let from = &snapshots[i - 1];
            let to = &snapshots[i];

            // Get changes for the relevant nodes
            let mut stmt = self.conn().prepare(
                "SELECT doc_id, operation, old_data, new_data, field_changes
                 FROM _deltas
                 WHERE collection = ?1 AND from_snapshot = ?2 AND to_snapshot = ?3",
            )?;

            let mut changes = Vec::new();
            let mut rows = stmt.query(params![collection, from.id, to.id])?;

            while let Some(row) = rows.next()? {
                let doc_id: String = row.get(0)?;

                // Only include changes for relevant nodes
                if !node_ids.contains(&doc_id) {
                    continue;
                }

                let operation_str: String = row.get(1)?;
                let old_data_str: Option<String> = row.get(2)?;
                let new_data_str: Option<String> = row.get(3)?;
                let field_changes_str: Option<String> = row.get(4)?;

                let operation = match operation_str.as_str() {
                    "created" => DeltaOperation::Created,
                    "modified" => DeltaOperation::Modified,
                    "deleted" => DeltaOperation::Deleted,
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

            if !changes.is_empty() {
                deltas.push(DeltaSummaryEntry {
                    from_snapshot: from.id.clone(),
                    to_snapshot: to.id.clone(),
                    timestamp: to.created_at,
                    changes,
                });
            }
        }

        Ok(deltas)
    }
}
