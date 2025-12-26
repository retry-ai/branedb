use crate::{Document, Result};
use rusqlite::params;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::storage::Storage;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SearchHit {
    pub id: String,
    pub score: f64,
    pub document: Value,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SearchResult {
    pub found: usize,
    pub hits: Vec<SearchHit>,
    pub search_time_ms: u64,
}

#[derive(Debug, Clone, Default)]
pub struct SearchOptions {
    pub query_by: Vec<String>,
    pub limit: Option<usize>,
    pub offset: Option<usize>,
}

impl Storage {
    /// Index a document for full-text search
    pub fn index_document(&self, collection: &str, doc: &Document) -> Result<()> {
        // Extract text content from document
        let content = self.extract_text_content(&doc.data);

        // Delete existing FTS entry if any
        self.conn().execute(
            "DELETE FROM _fts WHERE collection = ?1 AND doc_id = ?2",
            params![collection, doc.id],
        )?;

        // Insert into FTS
        self.conn().execute(
            "INSERT INTO _fts (collection, doc_id, content) VALUES (?1, ?2, ?3)",
            params![collection, doc.id, content],
        )?;

        Ok(())
    }

    /// Remove document from FTS index
    pub fn unindex_document(&self, collection: &str, doc_id: &str) -> Result<()> {
        self.conn().execute(
            "DELETE FROM _fts WHERE collection = ?1 AND doc_id = ?2",
            params![collection, doc_id],
        )?;
        Ok(())
    }

    /// Search documents using FTS5
    pub fn search(
        &self,
        collection: &str,
        query: &str,
        options: &SearchOptions,
    ) -> Result<SearchResult> {
        let start = std::time::Instant::now();
        let limit = options.limit.unwrap_or(20);
        let offset = options.offset.unwrap_or(0);

        // Search FTS and join with documents
        let mut stmt = self.conn().prepare(
            r#"
            SELECT 
                d.id,
                d.data,
                bm25(_fts) as score
            FROM _fts f
            JOIN _documents d ON f.collection = d.collection AND f.doc_id = d.id
            WHERE f.collection = ?1 AND _fts MATCH ?2
            ORDER BY score
            LIMIT ?3 OFFSET ?4
            "#,
        )?;

        let mut hits = Vec::new();
        let mut rows = stmt.query(params![collection, query, limit as i64, offset as i64])?;

        while let Some(row) = rows.next()? {
            let id: String = row.get(0)?;
            let data_str: String = row.get(1)?;
            let score: f64 = row.get::<_, f64>(2)?.abs();
            let data: Value = serde_json::from_str(&data_str)?;

            hits.push(SearchHit {
                id,
                score,
                document: data,
            });
        }

        // Get total count
        let found: usize = self.conn().query_row(
            "SELECT COUNT(*) FROM _fts WHERE collection = ?1 AND _fts MATCH ?2",
            params![collection, query],
            |r| r.get(0),
        )?;

        let search_time_ms = start.elapsed().as_millis() as u64;

        Ok(SearchResult {
            found,
            hits,
            search_time_ms,
        })
    }

    fn extract_text_content(&self, data: &Value) -> String {
        let mut parts = Vec::new();
        self.collect_text_values(data, &mut parts);
        parts.join(" ")
    }

    fn collect_text_values(&self, value: &Value, parts: &mut Vec<String>) {
        match value {
            Value::String(s) => parts.push(s.clone()),
            Value::Object(map) => {
                for v in map.values() {
                    self.collect_text_values(v, parts);
                }
            }
            Value::Array(arr) => {
                for v in arr {
                    self.collect_text_values(v, parts);
                }
            }
            _ => {}
        }
    }
}