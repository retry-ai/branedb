use crate::Result;
use rusqlite::Connection;
use std::path::Path;

pub struct Storage {
    conn: Connection,
}

impl Storage {
    pub fn open<P: AsRef<Path>>(path: P) -> Result<Self> {
        let conn = Connection::open(path)?;
        let storage = Self { conn };
        storage.init_schema()?;
        Ok(storage)
    }

    pub fn memory() -> Result<Self> {
        let conn = Connection::open_in_memory()?;
        let storage = Self { conn };
        storage.init_schema()?;
        Ok(storage)
    }

    fn init_schema(&self) -> Result<()> {
        self.conn.execute_batch(
            r#"
            -- Collection metadata
            CREATE TABLE IF NOT EXISTS _collections (
                name TEXT PRIMARY KEY,
                schema JSON NOT NULL,
                created_at INTEGER NOT NULL,
                updated_at INTEGER NOT NULL
            );

            -- Documents
            CREATE TABLE IF NOT EXISTS _documents (
                collection TEXT NOT NULL,
                id TEXT NOT NULL,
                data JSON NOT NULL,
                created_at INTEGER NOT NULL,
                updated_at INTEGER NOT NULL,
                PRIMARY KEY (collection, id)
            );

            -- Full-text search
            CREATE VIRTUAL TABLE IF NOT EXISTS _fts USING fts5(
                collection,
                doc_id,
                content,
                tokenize='unicode61'
            );

            -- Edges
            CREATE TABLE IF NOT EXISTS _edges (
                collection TEXT NOT NULL,
                source TEXT NOT NULL,
                target TEXT NOT NULL,
                edge_type TEXT NOT NULL,
                PRIMARY KEY (collection, source, edge_type, target)
            );

            CREATE INDEX IF NOT EXISTS _edges_target
                ON _edges(collection, target, edge_type);

            -- PageRank cache
            CREATE TABLE IF NOT EXISTS _pagerank (
                collection TEXT NOT NULL,
                doc_id TEXT NOT NULL,
                rank REAL NOT NULL,
                computed_at INTEGER NOT NULL,
                PRIMARY KEY (collection, doc_id)
            );

            -- ============================================
            -- TEMPORAL FEATURES (Snapshots & Deltas)
            -- ============================================

            -- Snapshots (point-in-time versions of the graph)
            CREATE TABLE IF NOT EXISTS _snapshots (
                collection TEXT NOT NULL,
                snapshot_id TEXT NOT NULL,
                parent_id TEXT,
                branch TEXT NOT NULL DEFAULT 'main',
                created_at INTEGER NOT NULL,
                metadata JSON,
                is_materialized INTEGER NOT NULL DEFAULT 0,  -- 1 = full snapshot, 0 = delta only
                PRIMARY KEY (collection, snapshot_id)
            );

            CREATE INDEX IF NOT EXISTS _snapshots_time
                ON _snapshots(collection, created_at);

            CREATE INDEX IF NOT EXISTS _snapshots_branch
                ON _snapshots(collection, branch, created_at);

            CREATE INDEX IF NOT EXISTS _snapshots_materialized
                ON _snapshots(collection, is_materialized, created_at);

            -- Document state per snapshot (copy-on-write)
            -- Only stores documents that changed from parent snapshot
            CREATE TABLE IF NOT EXISTS _document_states (
                collection TEXT NOT NULL,
                snapshot_id TEXT NOT NULL,
                doc_id TEXT NOT NULL,
                state TEXT NOT NULL,  -- 'active' or 'deleted'
                data JSON,            -- NULL means inherit from parent
                PRIMARY KEY (collection, snapshot_id, doc_id)
            );

            CREATE INDEX IF NOT EXISTS _document_states_doc
                ON _document_states(collection, doc_id);

            -- Edge state per snapshot
            CREATE TABLE IF NOT EXISTS _edge_states (
                collection TEXT NOT NULL,
                snapshot_id TEXT NOT NULL,
                source TEXT NOT NULL,
                target TEXT NOT NULL,
                edge_type TEXT NOT NULL,
                state TEXT NOT NULL,  -- 'active' or 'deleted'
                PRIMARY KEY (collection, snapshot_id, source, target, edge_type)
            );

            -- Deltas (diffs auto-computed between snapshots)
            CREATE TABLE IF NOT EXISTS _deltas (
                collection TEXT NOT NULL,
                from_snapshot TEXT NOT NULL,
                to_snapshot TEXT NOT NULL,
                doc_id TEXT NOT NULL,
                operation TEXT NOT NULL,  -- 'created', 'modified', 'deleted', 'renamed'
                old_data JSON,
                new_data JSON,
                field_changes JSON,
                PRIMARY KEY (collection, from_snapshot, to_snapshot, doc_id)
            );

            CREATE INDEX IF NOT EXISTS _deltas_doc
                ON _deltas(collection, doc_id);

            -- Snapshot reports (user or LLM-provided summaries)
            CREATE TABLE IF NOT EXISTS _snapshot_reports (
                collection TEXT NOT NULL,
                snapshot_id TEXT NOT NULL,
                report_type TEXT NOT NULL,
                content JSON NOT NULL,
                created_at INTEGER NOT NULL,
                PRIMARY KEY (collection, snapshot_id, report_type)
            );

            -- Delta reports (user or LLM-provided change summaries)
            CREATE TABLE IF NOT EXISTS _delta_reports (
                collection TEXT NOT NULL,
                from_snapshot TEXT NOT NULL,
                to_snapshot TEXT NOT NULL,
                report_type TEXT NOT NULL,
                content JSON NOT NULL,
                created_at INTEGER NOT NULL,
                PRIMARY KEY (collection, from_snapshot, to_snapshot, report_type)
            );

            -- Collection-level setting for temporal features
            -- Stored as metadata in _collections.schema JSON
            "#,
        )?;
        Ok(())
    }

    pub(crate) fn conn(&self) -> &Connection {
        &self.conn
    }
}
