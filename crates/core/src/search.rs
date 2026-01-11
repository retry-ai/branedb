use crate::filter::FilterOp;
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
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pagerank: Option<f64>,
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
    pub filter_by: Option<String>,
    pub sort_by: Option<String>, // e.g. "name:asc", "_score:desc", "_rank:desc"
    pub limit: Option<usize>,
    pub offset: Option<usize>,
}

#[derive(Debug, Clone)]
enum SortField {
    Score,
    PageRank,
    Field(String),
}

#[derive(Debug, Clone)]
struct SortSpec {
    field: SortField,
    descending: bool,
}

/// Internal parameters for search pagination
/// Groups limit, offset, and timing to reduce function argument count
struct PaginationParams {
    limit: usize,
    offset: usize,
    start: std::time::Instant,
}

impl SortSpec {
    fn parse(s: &str) -> Self {
        let parts: Vec<&str> = s.split(':').collect();
        let field_name = parts[0].trim();
        let descending = parts.get(1).map(|d| d.trim() == "desc").unwrap_or(true);

        let field = match field_name {
            "_score" => SortField::Score,
            "_rank" | "_pagerank" => SortField::PageRank,
            name => SortField::Field(name.to_string()),
        };

        SortSpec { field, descending }
    }
}

/// Escape a query string for FTS5 MATCH
///
/// FTS5 has special syntax characters (-, ., *, ", (, ), etc.) that can cause
/// query parsing errors. This function wraps the query in double quotes to
/// make it a phrase search where all characters are treated literally.
///
/// Internal double quotes are escaped by doubling them.
fn escape_fts5_query(query: &str) -> String {
    // Escape internal double quotes by doubling them
    let escaped = query.replace('"', "\"\"");
    // Wrap in double quotes to make it a phrase search
    format!("\"{}\"", escaped)
}

impl Storage {
    /// Index a document for full-text search
    ///
    /// Uses schema-aware indexing: only indexes fields marked as `searchable: true`.
    /// If no schema exists or no fields are marked searchable, indexes all text fields
    /// for backwards compatibility.
    pub fn index_document(&self, collection: &str, doc: &Document) -> Result<()> {
        // Get searchable fields from schema
        let searchable_fields = self.get_searchable_fields(collection);

        let content = if searchable_fields.is_empty() {
            // No schema or no searchable fields defined - index everything (backwards compatible)
            self.extract_text_content(&doc.data)
        } else {
            // Schema-aware indexing - only index searchable fields
            self.extract_searchable_content(&doc.data, &searchable_fields)
        };

        self.conn().execute(
            "DELETE FROM _fts WHERE collection = ?1 AND doc_id = ?2",
            params![collection, doc.id],
        )?;

        self.conn().execute(
            "INSERT INTO _fts (collection, doc_id, content) VALUES (?1, ?2, ?3)",
            params![collection, doc.id, content],
        )?;

        Ok(())
    }

    /// Get all searchable field names from the collection schema
    fn get_searchable_fields(&self, collection: &str) -> Vec<String> {
        let schema = match self.get_collection_schema(collection) {
            Ok(s) => s,
            Err(_) => return Vec::new(),
        };

        let mut searchable = Vec::new();

        // Collect from legacy fields
        for field in &schema.fields {
            if field.searchable {
                searchable.push(field.name.clone());
            }
        }

        // Collect from type definitions
        for type_def in schema.types.values() {
            for field in &type_def.fields {
                if field.searchable && !searchable.contains(&field.name) {
                    searchable.push(field.name.clone());
                }
            }
        }

        searchable
    }

    /// Extract text content only from specified searchable fields
    fn extract_searchable_content(&self, data: &Value, searchable_fields: &[String]) -> String {
        let mut parts = Vec::new();

        if let Value::Object(map) = data {
            for field_name in searchable_fields {
                if let Some(value) = map.get(field_name) {
                    self.collect_text_values(value, &mut parts);
                }
            }
        }

        parts.join(" ")
    }

    /// Remove document from FTS index
    pub fn unindex_document(&self, collection: &str, doc_id: &str) -> Result<()> {
        self.conn().execute(
            "DELETE FROM _fts WHERE collection = ?1 AND doc_id = ?2",
            params![collection, doc_id],
        )?;
        Ok(())
    }

    /// Reindex all documents in a collection
    ///
    /// Call this after changing schema searchable fields to rebuild the FTS index.
    /// Returns the number of documents reindexed.
    pub fn reindex_collection(&self, collection: &str) -> Result<usize> {
        // Get all documents
        let mut stmt = self.conn().prepare(
            "SELECT id, data FROM _documents WHERE collection = ?1"
        )?;
        let mut rows = stmt.query(params![collection])?;

        let mut docs = Vec::new();
        while let Some(row) = rows.next()? {
            let id: String = row.get(0)?;
            let data_str: String = row.get(1)?;
            let data: Value = serde_json::from_str(&data_str)?;
            docs.push(Document { id, data });
        }
        drop(rows);
        drop(stmt);

        // Clear existing FTS entries for collection
        self.conn().execute(
            "DELETE FROM _fts WHERE collection = ?1",
            params![collection],
        )?;

        // Reindex each document
        let count = docs.len();
        for doc in &docs {
            self.index_document(collection, doc)?;
        }

        Ok(count)
    }

    /// Search documents using FTS5 with optional filters and sorting
    ///
    /// OPTIMIZATION: Uses SQL-side pagination with LEFT JOIN for PageRank
    /// - Reduces memory from O(total_matches) to O(limit)
    /// - Eliminates N+1 queries for PageRank
    /// - Pushes ORDER BY and LIMIT/OFFSET to SQLite
    pub fn search(
        &self,
        collection: &str,
        query: &str,
        options: &SearchOptions,
    ) -> Result<SearchResult> {
        let start = std::time::Instant::now();
        let limit = options.limit.unwrap_or(20);
        let offset = options.offset.unwrap_or(0);

        // Escape query for FTS5 to handle special characters like dots, hyphens, etc.
        let escaped_query = escape_fts5_query(query);

        // Parse filter if provided
        let filter = if let Some(filter_str) = &options.filter_by {
            Some(FilterOp::parse(filter_str).map_err(crate::Error::InvalidSchema)?)
        } else {
            None
        };

        // Parse sort spec
        let sort_spec = options.sort_by.as_ref().map(|s| SortSpec::parse(s));

        // Determine sort type for SQL
        let sort_type = match &sort_spec {
            Some(spec) => match &spec.field {
                SortField::Score => "score",
                SortField::PageRank => "pagerank",
                SortField::Field(_) => "field", // Handled in Rust for JSON fields
            },
            None => "score",
        };

        let sort_descending = sort_spec.as_ref().map(|s| s.descending).unwrap_or(true);

        // If we have a filter or field sort, we need to handle pagination in Rust
        // because we can't push complex JSON filters to SQLite efficiently
        let needs_rust_pagination = filter.is_some()
            || matches!(
                &sort_spec,
                Some(SortSpec {
                    field: SortField::Field(_),
                    ..
                })
            );

        let pagination = PaginationParams {
            limit,
            offset,
            start,
        };

        if needs_rust_pagination {
            // Fall back to in-memory pagination for complex cases
            self.search_with_rust_pagination(
                collection,
                &escaped_query,
                &filter,
                &sort_spec,
                pagination,
            )
        } else {
            // OPTIMIZATION: Use SQL-side pagination with LEFT JOIN for PageRank
            self.search_with_sql_pagination(
                collection,
                &escaped_query,
                sort_type,
                sort_descending,
                pagination,
            )
        }
    }

    /// Search with SQL-side pagination - optimal for simple queries
    fn search_with_sql_pagination(
        &self,
        collection: &str,
        query: &str,
        sort_type: &str,
        sort_descending: bool,
        pagination: PaginationParams,
    ) -> Result<SearchResult> {
        let PaginationParams {
            limit,
            offset,
            start,
        } = pagination;
        // First, get total count for 'found' field
        let found: usize = {
            let mut count_stmt = self
                .conn()
                .prepare("SELECT COUNT(*) FROM _fts WHERE collection = ?1 AND _fts MATCH ?2")?;
            count_stmt.query_row(params![collection, query], |row| row.get(0))?
        };

        // Build SQL with pagination pushed down and PageRank LEFT JOIN
        // This eliminates N+1 queries for PageRank and only returns needed rows
        let sql = if sort_type == "pagerank" {
            if sort_descending {
                r#"
                SELECT d.id, d.data, ABS(bm25(_fts)) as bm25_score, COALESCE(p.rank, 0.0) as pagerank
                FROM _fts f
                JOIN _documents d ON f.collection = d.collection AND f.doc_id = d.id
                LEFT JOIN _pagerank p ON p.collection = d.collection AND p.doc_id = d.id
                WHERE f.collection = ?1 AND _fts MATCH ?2
                ORDER BY pagerank DESC
                LIMIT ?3 OFFSET ?4
                "#
            } else {
                r#"
                SELECT d.id, d.data, ABS(bm25(_fts)) as bm25_score, COALESCE(p.rank, 0.0) as pagerank
                FROM _fts f
                JOIN _documents d ON f.collection = d.collection AND f.doc_id = d.id
                LEFT JOIN _pagerank p ON p.collection = d.collection AND p.doc_id = d.id
                WHERE f.collection = ?1 AND _fts MATCH ?2
                ORDER BY pagerank ASC
                LIMIT ?3 OFFSET ?4
                "#
            }
        } else {
            // Default: sort by BM25 score
            if sort_descending {
                r#"
                SELECT d.id, d.data, ABS(bm25(_fts)) as bm25_score, COALESCE(p.rank, 0.0) as pagerank
                FROM _fts f
                JOIN _documents d ON f.collection = d.collection AND f.doc_id = d.id
                LEFT JOIN _pagerank p ON p.collection = d.collection AND p.doc_id = d.id
                WHERE f.collection = ?1 AND _fts MATCH ?2
                ORDER BY bm25_score DESC
                LIMIT ?3 OFFSET ?4
                "#
            } else {
                r#"
                SELECT d.id, d.data, ABS(bm25(_fts)) as bm25_score, COALESCE(p.rank, 0.0) as pagerank
                FROM _fts f
                JOIN _documents d ON f.collection = d.collection AND f.doc_id = d.id
                LEFT JOIN _pagerank p ON p.collection = d.collection AND p.doc_id = d.id
                WHERE f.collection = ?1 AND _fts MATCH ?2
                ORDER BY bm25_score ASC
                LIMIT ?3 OFFSET ?4
                "#
            }
        };

        let mut stmt = self.conn().prepare(sql)?;
        let mut rows = stmt.query(params![collection, query, limit as i64, offset as i64])?;

        // Only parse documents we're actually returning
        let mut hits = Vec::with_capacity(limit);
        while let Some(row) = rows.next()? {
            let id: String = row.get(0)?;
            let data_str: String = row.get(1)?;
            let score: f64 = row.get(2)?;
            let pagerank: f64 = row.get(3)?;

            let data: Value = serde_json::from_str(&data_str)?;

            hits.push(SearchHit {
                id,
                score,
                document: data,
                pagerank: Some(pagerank),
            });
        }

        let search_time_ms = start.elapsed().as_millis() as u64;

        Ok(SearchResult {
            found,
            hits,
            search_time_ms,
        })
    }

    /// Search with Rust-side pagination - for complex filters and field sorts
    fn search_with_rust_pagination(
        &self,
        collection: &str,
        query: &str,
        filter: &Option<FilterOp>,
        sort_spec: &Option<SortSpec>,
        pagination: PaginationParams,
    ) -> Result<SearchResult> {
        let PaginationParams {
            limit,
            offset,
            start,
        } = pagination;
        // Search FTS with LEFT JOIN for PageRank (eliminates N+1 queries)
        let mut stmt = self.conn().prepare(
            r#"
            SELECT
                d.id,
                d.data,
                ABS(bm25(_fts)) as score,
                COALESCE(p.rank, 0.0) as pagerank
            FROM _fts f
            JOIN _documents d ON f.collection = d.collection AND f.doc_id = d.id
            LEFT JOIN _pagerank p ON p.collection = d.collection AND p.doc_id = d.id
            WHERE f.collection = ?1 AND _fts MATCH ?2
            "#,
        )?;

        let mut all_hits = Vec::new();
        let mut rows = stmt.query(params![collection, query])?;

        while let Some(row) = rows.next()? {
            let id: String = row.get(0)?;
            let data_str: String = row.get(1)?;
            let score: f64 = row.get(2)?;
            let pagerank: f64 = row.get(3)?;
            let data: Value = serde_json::from_str(&data_str)?;

            // Apply filter
            if let Some(ref f) = filter {
                if !f.matches(&data) {
                    continue;
                }
            }

            all_hits.push(SearchHit {
                id,
                score,
                document: data,
                pagerank: Some(pagerank),
            });
        }

        // Apply sorting
        if let Some(ref spec) = sort_spec {
            all_hits.sort_by(|a, b| {
                let cmp = match &spec.field {
                    SortField::Score => a
                        .score
                        .partial_cmp(&b.score)
                        .unwrap_or(std::cmp::Ordering::Equal),
                    SortField::PageRank => {
                        let ra = a.pagerank.unwrap_or(0.0);
                        let rb = b.pagerank.unwrap_or(0.0);
                        ra.partial_cmp(&rb).unwrap_or(std::cmp::Ordering::Equal)
                    }
                    SortField::Field(name) => {
                        let va = Self::get_sort_value(&a.document, name);
                        let vb = Self::get_sort_value(&b.document, name);
                        va.partial_cmp(&vb).unwrap_or(std::cmp::Ordering::Equal)
                    }
                };
                if spec.descending {
                    cmp.reverse()
                } else {
                    cmp
                }
            });
        } else {
            // Default: sort by score descending
            all_hits.sort_by(|a, b| {
                b.score
                    .partial_cmp(&a.score)
                    .unwrap_or(std::cmp::Ordering::Equal)
            });
        }

        let found = all_hits.len();

        // Apply pagination
        let hits: Vec<SearchHit> = all_hits.into_iter().skip(offset).take(limit).collect();

        let search_time_ms = start.elapsed().as_millis() as u64;

        Ok(SearchResult {
            found,
            hits,
            search_time_ms,
        })
    }

    fn get_sort_value(doc: &Value, field: &str) -> SortValue {
        match doc.get(field) {
            Some(Value::String(s)) => SortValue::String(s.clone()),
            Some(Value::Number(n)) => SortValue::Number(n.as_f64().unwrap_or(0.0)),
            Some(Value::Bool(b)) => SortValue::Number(if *b { 1.0 } else { 0.0 }),
            _ => SortValue::Null,
        }
    }

    fn extract_text_content(&self, data: &Value) -> String {
        let mut parts = Vec::new();
        self.collect_text_values(data, &mut parts);
        parts.join(" ")
    }

    #[allow(clippy::only_used_in_recursion)]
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

#[derive(Debug, Clone, PartialEq, PartialOrd)]
enum SortValue {
    Null,
    Number(f64),
    String(String),
}
