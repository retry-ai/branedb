use crate::filter::FilterOp;
use crate::Result;
use rusqlite::params;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::HashMap;

use crate::storage::Storage;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FacetCount {
    pub value: String,
    pub count: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FacetResult {
    pub field: String,
    pub counts: Vec<FacetCount>,
    pub total: usize,
}

impl Storage {
    /// Compute facet counts for specified fields
    pub fn compute_facets(
        &self,
        collection: &str,
        fields: &[String],
        filter_by: Option<&str>,
    ) -> Result<Vec<FacetResult>> {
        // Parse filter if provided
        let filter = if let Some(filter_str) = filter_by {
            Some(FilterOp::parse(filter_str).map_err(crate::Error::InvalidSchema)?)
        } else {
            None
        };

        // Get all documents
        let mut stmt = self
            .conn()
            .prepare("SELECT data FROM _documents WHERE collection = ?1")?;
        let mut rows = stmt.query(params![collection])?;

        // Count values for each field
        let mut field_counts: HashMap<String, HashMap<String, usize>> = HashMap::new();
        for field in fields {
            field_counts.insert(field.clone(), HashMap::new());
        }

        let mut total_docs = 0;

        while let Some(row) = rows.next()? {
            let data_str: String = row.get(0)?;
            let data: Value = serde_json::from_str(&data_str)?;

            // Apply filter
            if let Some(ref f) = filter {
                if !f.matches(&data) {
                    continue;
                }
            }

            total_docs += 1;

            for field in fields {
                if let Some(value) = data.get(field) {
                    let counts = field_counts.get_mut(field).unwrap();

                    match value {
                        Value::String(s) => {
                            *counts.entry(s.clone()).or_insert(0) += 1;
                        }
                        Value::Number(n) => {
                            *counts.entry(n.to_string()).or_insert(0) += 1;
                        }
                        Value::Bool(b) => {
                            *counts.entry(b.to_string()).or_insert(0) += 1;
                        }
                        Value::Array(arr) => {
                            // Count each array element separately
                            for item in arr {
                                if let Some(s) = item.as_str() {
                                    *counts.entry(s.to_string()).or_insert(0) += 1;
                                }
                            }
                        }
                        _ => {}
                    }
                }
            }
        }

        // Build results, sorted by count descending
        let mut results = Vec::new();
        for field in fields {
            let counts = field_counts.remove(field).unwrap_or_default();
            let mut count_vec: Vec<FacetCount> = counts
                .into_iter()
                .map(|(value, count)| FacetCount { value, count })
                .collect();

            count_vec.sort_by(|a, b| b.count.cmp(&a.count));

            results.push(FacetResult {
                field: field.clone(),
                counts: count_vec,
                total: total_docs,
            });
        }

        Ok(results)
    }

    /// Compute facets from search results
    pub fn search_with_facets(
        &self,
        collection: &str,
        query: &str,
        facet_fields: &[String],
        filter_by: Option<&str>,
    ) -> Result<(Vec<crate::SearchHit>, Vec<FacetResult>)> {
        use crate::search::SearchOptions;

        // First do the search
        let options = SearchOptions {
            filter_by: filter_by.map(String::from),
            limit: Some(1000), // Get all for faceting
            ..Default::default()
        };

        let search_result = self.search(collection, query, &options)?;

        // Compute facets from search results
        let mut field_counts: HashMap<String, HashMap<String, usize>> = HashMap::new();
        for field in facet_fields {
            field_counts.insert(field.clone(), HashMap::new());
        }

        for hit in &search_result.hits {
            for field in facet_fields {
                if let Some(value) = hit.document.get(field) {
                    let counts = field_counts.get_mut(field).unwrap();

                    match value {
                        Value::String(s) => {
                            *counts.entry(s.clone()).or_insert(0) += 1;
                        }
                        Value::Number(n) => {
                            *counts.entry(n.to_string()).or_insert(0) += 1;
                        }
                        Value::Bool(b) => {
                            *counts.entry(b.to_string()).or_insert(0) += 1;
                        }
                        Value::Array(arr) => {
                            for item in arr {
                                if let Some(s) = item.as_str() {
                                    *counts.entry(s.to_string()).or_insert(0) += 1;
                                }
                            }
                        }
                        _ => {}
                    }
                }
            }
        }

        // Build facet results
        let mut facets = Vec::new();
        for field in facet_fields {
            let counts = field_counts.remove(field).unwrap_or_default();
            let mut count_vec: Vec<FacetCount> = counts
                .into_iter()
                .map(|(value, count)| FacetCount { value, count })
                .collect();

            count_vec.sort_by(|a, b| b.count.cmp(&a.count));

            facets.push(FacetResult {
                field: field.clone(),
                counts: count_vec,
                total: search_result.found,
            });
        }

        Ok((search_result.hits, facets))
    }
}
