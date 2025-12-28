use crate::{Document, Result};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};

use crate::storage::Storage;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Edge {
    pub source: String,
    pub target: String,
    #[serde(rename = "type")]
    pub edge_type: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GraphNode {
    pub id: String,
    #[serde(rename = "type")]
    pub node_type: Option<String>,
    pub document: Option<serde_json::Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub _depth: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub _is_hit: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Subgraph {
    pub nodes: Vec<GraphNode>,
    pub edges: Vec<Edge>,
}

#[derive(Debug, Clone, Default)]
pub struct ExpandOptions {
    pub depth: usize,
    pub edge_types: Option<Vec<String>>,
    pub max_nodes: Option<usize>,
}

impl Storage {
    /// Expand graph from seed nodes using BFS
    ///
    /// OPTIMIZATION: Uses batched queries to reduce database round-trips
    /// - Batches edge queries per BFS level using IN clauses
    /// - Batches document loading in a single query at the end
    /// - Reduces queries from O(3N) to O(depth + 1)
    pub fn expand(
        &self,
        collection: &str,
        seed_ids: &[String],
        options: &ExpandOptions,
    ) -> Result<Subgraph> {
        let max_nodes = options.max_nodes.unwrap_or(500);
        let depth = options.depth;

        let mut visited: HashSet<String> = HashSet::new();
        let mut node_depths: HashMap<String, usize> = HashMap::new();
        let mut all_edges: Vec<Edge> = Vec::new();
        let mut frontier: Vec<String> = Vec::new();

        // Initialize with seeds
        for id in seed_ids {
            if visited.insert(id.clone()) {
                node_depths.insert(id.clone(), 0);
                frontier.push(id.clone());
            }
        }

        // BFS traversal with batched edge queries per level
        for current_depth in 0..depth {
            if frontier.is_empty() {
                break;
            }

            // OPTIMIZATION: Batch query all edges for the current frontier in ONE query
            let edges = self.get_edges_batch(collection, &frontier, &options.edge_types)?;

            let mut next_frontier = Vec::new();

            for edge in edges {
                // Check if we should add this edge
                let source_visited = visited.contains(&edge.source);
                let target_visited = visited.contains(&edge.target);

                // Always add edges between visited nodes
                if source_visited && target_visited {
                    all_edges.push(edge);
                    continue;
                }

                // Add new nodes if we have capacity
                if visited.len() < max_nodes {
                    all_edges.push(edge.clone());

                    if !source_visited {
                        visited.insert(edge.source.clone());
                        node_depths.insert(edge.source.clone(), current_depth + 1);
                        next_frontier.push(edge.source);
                    }
                    if !target_visited {
                        visited.insert(edge.target.clone());
                        node_depths.insert(edge.target.clone(), current_depth + 1);
                        next_frontier.push(edge.target);
                    }
                }
            }

            frontier = next_frontier;
        }

        // OPTIMIZATION: Batch load all documents in ONE query
        let doc_map = self.get_documents_batch(collection, &visited)?;

        // Build nodes with hydrated documents
        let mut nodes = Vec::new();
        for node_id in &visited {
            let doc = doc_map.get(node_id);
            let node_type = doc.and_then(|d| {
                d.data
                    .get("type")
                    .and_then(|v| v.as_str())
                    .map(|s| s.to_string())
            });

            nodes.push(GraphNode {
                id: node_id.clone(),
                node_type,
                document: doc.map(|d| d.data.clone()),
                _depth: node_depths.get(node_id).copied(),
                _is_hit: Some(seed_ids.contains(node_id)),
            });
        }

        Ok(Subgraph {
            nodes,
            edges: all_edges,
        })
    }

    /// OPTIMIZATION: Batch query edges for multiple nodes in a single database call
    /// Reduces queries from 2N (outbound + inbound per node) to 1
    fn get_edges_batch(
        &self,
        collection: &str,
        node_ids: &[String],
        edge_types: &Option<Vec<String>>,
    ) -> Result<Vec<Edge>> {
        if node_ids.is_empty() {
            return Ok(Vec::new());
        }

        // Build placeholders for IN clause
        let node_placeholders: String = (0..node_ids.len())
            .map(|i| format!("?{}", i + 2))
            .collect::<Vec<_>>()
            .join(",");

        let (sql, params) = if let Some(types) = edge_types {
            if types.is_empty() {
                return Ok(Vec::new());
            }

            // Build placeholders for edge types
            let type_offset = node_ids.len() + 2;
            let type_placeholders: String = (0..types.len())
                .map(|i| format!("?{}", type_offset + i))
                .collect::<Vec<_>>()
                .join(",");

            let sql = format!(
                "SELECT source, target, edge_type FROM _edges
                 WHERE collection = ?1
                 AND (source IN ({}) OR target IN ({}))
                 AND edge_type IN ({})",
                node_placeholders, node_placeholders, type_placeholders
            );

            // Build params: collection, node_ids..., edge_types...
            let mut all_params: Vec<String> = vec![collection.to_string()];
            all_params.extend(node_ids.iter().cloned());
            all_params.extend(types.iter().cloned());
            (sql, all_params)
        } else {
            let sql = format!(
                "SELECT source, target, edge_type FROM _edges
                 WHERE collection = ?1
                 AND (source IN ({}) OR target IN ({}))",
                node_placeholders, node_placeholders
            );

            let mut all_params: Vec<String> = vec![collection.to_string()];
            all_params.extend(node_ids.iter().cloned());
            (sql, all_params)
        };

        let mut stmt = self.conn().prepare(&sql)?;
        let mut edges = Vec::new();
        let mut rows = stmt.query(rusqlite::params_from_iter(params.iter()))?;

        while let Some(row) = rows.next()? {
            edges.push(Edge {
                source: row.get(0)?,
                target: row.get(1)?,
                edge_type: row.get(2)?,
            });
        }

        Ok(edges)
    }

    /// OPTIMIZATION: Batch load documents for multiple IDs in a single database call
    /// Reduces queries from N to 1
    fn get_documents_batch(
        &self,
        collection: &str,
        doc_ids: &HashSet<String>,
    ) -> Result<HashMap<String, Document>> {
        if doc_ids.is_empty() {
            return Ok(HashMap::new());
        }

        let ids: Vec<&String> = doc_ids.iter().collect();
        let placeholders: String = (0..ids.len())
            .map(|i| format!("?{}", i + 2))
            .collect::<Vec<_>>()
            .join(",");

        let sql = format!(
            "SELECT id, data FROM _documents WHERE collection = ?1 AND id IN ({})",
            placeholders
        );

        let mut all_params: Vec<String> = vec![collection.to_string()];
        all_params.extend(ids.iter().map(|s| (*s).clone()));

        let mut stmt = self.conn().prepare(&sql)?;
        let mut rows = stmt.query(rusqlite::params_from_iter(all_params.iter()))?;

        let mut docs = HashMap::new();
        while let Some(row) = rows.next()? {
            let id: String = row.get(0)?;
            let data_str: String = row.get(1)?;
            let data: serde_json::Value = serde_json::from_str(&data_str)?;
            docs.insert(id.clone(), Document { id, data });
        }

        Ok(docs)
    }
}
