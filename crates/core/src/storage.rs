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
            "#,
        )?;
        Ok(())
    }

    pub(crate) fn conn(&self) -> &Connection {
        &self.conn
    }
}
