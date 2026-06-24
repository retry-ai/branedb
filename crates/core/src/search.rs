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

/// Escape and prepare a query string for FTS5 MATCH
///
/// Converts a natural language query into an FTS5 query that:
/// 1. Splits on whitespace into individual terms
/// 2. Escapes each term by wrapping in quotes (handles special chars like -, ., etc.)
/// 3. Joins terms with OR for flexible matching
/// 4. Adds prefix matching (*) so "url" matches "urlFormat"
///
/// Examples:
/// - "URL handling" -> "url"* OR "handling"*
/// - "test-file" -> "test-file"*
fn escape_fts5_query(query: &str) -> String {
    let query_lower = query.to_lowercase();
    let terms: Vec<&str> = query_lower.split_whitespace().collect();

    if terms.is_empty() {
        return String::new();
    }

    // For single term, just wrap and add prefix match
    if terms.len() == 1 {
        let escaped = terms[0].replace('"', "\"\"");
        return format!("\"{}\"*", escaped);
    }

    // Multiple terms: join with OR and add prefix matching to each
    terms
        .iter()
        .map(|term| {
            let escaped = term.replace('"', "\"\"");
            format!("\"{}\"*", escaped)
        })
        .collect::<Vec<_>>()
        .join(" OR ")
}

impl Storage {
    /// Index a document for full-text search
    ///
    /// Uses schema-aware indexing: only indexes fields marked as `searchable: true`.
    /// If no schema exists or no fields are marked searchable, indexes all text fields
    /// for backwards compatibility.
    ///
    /// If the document type has `search_document_id: true`, the document ID is also
    /// included in the searchable content.
    pub fn index_document(&self, collection: &str, doc: &Document) -> Result<()> {
        // Get searchable fields from schema
        let searchable_fields = self.get_searchable_fields(collection);

        let mut content = if searchable_fields.is_empty() {
            // No schema or no searchable fields defined - index everything (backwards compatible)
            self.extract_text_content(&doc.data)
        } else {
            // Schema-aware indexing - only index searchable fields
            self.extract_searchable_content(&doc.data, &searchable_fields)
        };

        // Check if this document type has search_document_id enabled
        if self.should_search_document_id(collection, doc) {
            // Append document ID to searchable content
            // Extract just the name part after the type prefix (e.g., "file:test.js" -> "test.js")
            let id_part = doc.id.split(':').skip(1).collect::<Vec<_>>().join(":");
            let id_to_index = if id_part.is_empty() {
                &doc.id
            } else {
                &id_part
            };
            if !content.is_empty() {
                content.push(' ');
            }
            content.push_str(id_to_index);
        }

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

    /// Check if a document's type has search_document_id enabled
    fn should_search_document_id(&self, collection: &str, doc: &Document) -> bool {
        let schema = match self.get_collection_schema(collection) {
            Ok(s) => s,
            Err(_) => return false,
        };

        // Get document type from _type field or ID prefix
        let doc_type = doc
            .data
            .get("type")
            .or_else(|| doc.data.get("_type"))
            .and_then(|v| v.as_str())
            .unwrap_or_else(|| doc.id.split(':').next().unwrap_or(""));

        // Check if type definition has search_document_id enabled
        // First try exact type match, then fall back to _default or _untyped
        if let Some(type_def) = schema.types.get(doc_type) {
            return type_def.search_document_id;
        }

        // Fall back to _default type if it exists
        if let Some(default_def) = schema.types.get("_default") {
            return default_def.search_document_id;
        }

        // Fall back to _untyped type if it exists
        if let Some(untyped_def) = schema.types.get("_untyped") {
            return untyped_def.search_document_id;
        }

        false
    }

    /// Get all searchable field names from the collection schema
    pub fn get_searchable_fields(&self, collection: &str) -> Vec<String> {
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
        let mut stmt = self
            .conn()
            .prepare("SELECT id, data FROM _documents WHERE collection = ?1")?;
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
            Value::String(s) => {
                // Add original string
                parts.push(s.clone());
                // Also add camelCase/PascalCase split tokens for better searchability
                // e.g., "urlFormat" -> "url format"
                let tokens = tokenize_camel_case(s);
                if tokens.len() > 1 {
                    parts.push(tokens.join(" "));
                }
            }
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

/// Split camelCase and PascalCase strings into lowercase tokens
///
/// Examples:
/// - "urlFormat" -> ["url", "format"]
/// - "URLParser" -> ["url", "parser"]
/// - "getHTTPResponse" -> ["get", "http", "response"]
/// - "simple" -> ["simple"]
fn tokenize_camel_case(s: &str) -> Vec<String> {
    let mut tokens = Vec::new();
    let mut current = String::new();

    let chars: Vec<char> = s.chars().collect();
    let len = chars.len();

    for i in 0..len {
        let ch = chars[i];
        let next_ch = chars.get(i + 1);

        if ch.is_alphabetic() || ch.is_ascii_digit() {
            current.push(ch);

            // Check if we should split here
            let should_split = if let Some(&next) = next_ch {
                if !next.is_alphabetic() && !next.is_ascii_digit() {
                    // Next is non-alphanumeric - will be handled as boundary
                    false
                } else if ch.is_lowercase() && next.is_uppercase() {
                    // camelCase boundary: lowercase followed by uppercase
                    true
                } else if ch.is_uppercase() && next.is_lowercase() && current.len() > 1 {
                    // Acronym boundary: "URLParser" - split before the last uppercase
                    // Push all but last char, keep last char for next token
                    let last = current.pop().unwrap();
                    if !current.is_empty() {
                        tokens.push(current.to_lowercase());
                    }
                    current = last.to_string();
                    false
                } else if ch.is_ascii_digit() && next.is_alphabetic() {
                    // Digit to letter boundary
                    true
                } else {
                    false
                }
            } else {
                false
            };

            if should_split && !current.is_empty() {
                tokens.push(current.to_lowercase());
                current = String::new();
            }
        } else {
            // Non-alphanumeric: word boundary
            if !current.is_empty() {
                tokens.push(current.to_lowercase());
                current = String::new();
            }
        }
    }

    if !current.is_empty() {
        tokens.push(current.to_lowercase());
    }

    tokens
}

#[derive(Debug, Clone, PartialEq, PartialOrd)]
enum SortValue {
    Null,
    Number(f64),
    String(String),
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_tokenize_camel_case() {
        assert_eq!(tokenize_camel_case("urlFormat"), vec!["url", "format"]);
        assert_eq!(tokenize_camel_case("URLParser"), vec!["url", "parser"]);
        assert_eq!(
            tokenize_camel_case("getHTTPResponse"),
            vec!["get", "http", "response"]
        );
        assert_eq!(tokenize_camel_case("simple"), vec!["simple"]);
        assert_eq!(tokenize_camel_case("PascalCase"), vec!["pascal", "case"]);
        assert_eq!(tokenize_camel_case("parseURL"), vec!["parse", "url"]);
        assert_eq!(
            tokenize_camel_case("test_with_underscores"),
            vec!["test", "with", "underscores"]
        );
    }

    #[test]
    fn test_escape_fts5_query_single_term() {
        let result = escape_fts5_query("url");
        assert_eq!(result, "\"url\"*");
    }

    #[test]
    fn test_escape_fts5_query_multiple_terms() {
        let result = escape_fts5_query("url handling");
        assert_eq!(result, "\"url\"* OR \"handling\"*");
    }

    #[test]
    fn test_escape_fts5_query_special_chars() {
        let result = escape_fts5_query("test-file");
        assert_eq!(result, "\"test-file\"*");
    }

    #[test]
    fn test_escape_fts5_query_case_insensitive() {
        let result = escape_fts5_query("URL Handling");
        assert_eq!(result, "\"url\"* OR \"handling\"*");
    }
}
