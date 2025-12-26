use crate::{Document, Result};
use rusqlite::params;
use serde::{Deserialize, Serialize};
use std::collections::{HashSet, VecDeque};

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
    pub fn expand(
        &self,
        collection: &str,
        seed_ids: &[String],
        options: &ExpandOptions,
    ) -> Result<Subgraph> {
        let max_nodes = options.max_nodes.unwrap_or(500);
        let depth = options.depth;

        let mut visited: HashSet<String> = HashSet::new();
        let mut node_depths: std::collections::HashMap<String, usize> =
            std::collections::HashMap::new();
        let mut edges: Vec<Edge> = Vec::new();
        let mut queue: VecDeque<(String, usize)> = VecDeque::new();

        // Initialize with seeds
        for id in seed_ids {
            if visited.insert(id.clone()) {
                node_depths.insert(id.clone(), 0);
                queue.push_back((id.clone(), 0));
            }
        }

        // BFS traversal
        while let Some((node_id, current_depth)) = queue.pop_front() {
            // Skip expansion if we've reached max depth, but still collect edges
            // between already-visited nodes
            if current_depth >= depth {
                continue;
            }

            // Get outbound edges - always collect edges between visited nodes
            let outbound = self.get_edges_from(collection, &node_id, &options.edge_types)?;
            for edge in outbound {
                // Only add edge if target is in visited set (for visualization)
                // or if we can still expand
                let target_visited = visited.contains(&edge.target);
                if target_visited {
                    edges.push(edge.clone());
                } else if visited.len() < max_nodes {
                    edges.push(edge.clone());
                    visited.insert(edge.target.clone());
                    node_depths.insert(edge.target.clone(), current_depth + 1);
                    queue.push_back((edge.target, current_depth + 1));
                }
            }

            // Get inbound edges - always collect edges between visited nodes
            let inbound = self.get_edges_to(collection, &node_id, &options.edge_types)?;
            for edge in inbound {
                let source_visited = visited.contains(&edge.source);
                if source_visited {
                    edges.push(edge.clone());
                } else if visited.len() < max_nodes {
                    edges.push(edge.clone());
                    visited.insert(edge.source.clone());
                    node_depths.insert(edge.source.clone(), current_depth + 1);
                    queue.push_back((edge.source, current_depth + 1));
                }
            }
        }

        // Hydrate nodes with documents
        let mut nodes = Vec::new();
        for node_id in &visited {
            let doc = self.get_document_optional(collection, node_id)?;
            let node_type = doc.as_ref().and_then(|d| {
                d.data
                    .get("type")
                    .and_then(|v| v.as_str())
                    .map(|s| s.to_string())
            });

            nodes.push(GraphNode {
                id: node_id.clone(),
                node_type,
                document: doc.map(|d| d.data),
                _depth: node_depths.get(node_id).copied(),
                _is_hit: Some(seed_ids.contains(node_id)),
            });
        }

        Ok(Subgraph { nodes, edges })
    }

    fn get_edges_from(
        &self,
        collection: &str,
        source: &str,
        edge_types: &Option<Vec<String>>,
    ) -> Result<Vec<Edge>> {
        if let Some(types) = edge_types {
            if types.is_empty() {
                return Ok(Vec::new());
            }
            let placeholders: String = types.iter().map(|_| "?").collect::<Vec<_>>().join(",");
            let sql = format!(
                "SELECT source, target, edge_type FROM _edges 
                 WHERE collection = ?1 AND source = ?2 AND edge_type IN ({})",
                placeholders
            );
            let mut stmt = self.conn().prepare(&sql)?;

            let mut all_params: Vec<String> = vec![collection.to_string(), source.to_string()];
            all_params.extend(types.iter().cloned());

            let mut edges = Vec::new();
            let mut rows = stmt.query(rusqlite::params_from_iter(all_params.iter()))?;

            while let Some(row) = rows.next()? {
                edges.push(Edge {
                    source: row.get(0)?,
                    target: row.get(1)?,
                    edge_type: row.get(2)?,
                });
            }
            Ok(edges)
        } else {
            let mut stmt = self.conn().prepare(
                "SELECT source, target, edge_type FROM _edges 
                 WHERE collection = ?1 AND source = ?2",
            )?;

            let mut edges = Vec::new();
            let mut rows = stmt.query(params![collection, source])?;

            while let Some(row) = rows.next()? {
                edges.push(Edge {
                    source: row.get(0)?,
                    target: row.get(1)?,
                    edge_type: row.get(2)?,
                });
            }
            Ok(edges)
        }
    }

    fn get_edges_to(
        &self,
        collection: &str,
        target: &str,
        edge_types: &Option<Vec<String>>,
    ) -> Result<Vec<Edge>> {
        if let Some(types) = edge_types {
            if types.is_empty() {
                return Ok(Vec::new());
            }
            let placeholders: String = types.iter().map(|_| "?").collect::<Vec<_>>().join(",");
            let sql = format!(
                "SELECT source, target, edge_type FROM _edges 
                 WHERE collection = ?1 AND target = ?2 AND edge_type IN ({})",
                placeholders
            );
            let mut stmt = self.conn().prepare(&sql)?;

            let mut all_params: Vec<String> = vec![collection.to_string(), target.to_string()];
            all_params.extend(types.iter().cloned());

            let mut edges = Vec::new();
            let mut rows = stmt.query(rusqlite::params_from_iter(all_params.iter()))?;

            while let Some(row) = rows.next()? {
                edges.push(Edge {
                    source: row.get(0)?,
                    target: row.get(1)?,
                    edge_type: row.get(2)?,
                });
            }
            Ok(edges)
        } else {
            let mut stmt = self.conn().prepare(
                "SELECT source, target, edge_type FROM _edges 
                 WHERE collection = ?1 AND target = ?2",
            )?;

            let mut edges = Vec::new();
            let mut rows = stmt.query(params![collection, target])?;

            while let Some(row) = rows.next()? {
                edges.push(Edge {
                    source: row.get(0)?,
                    target: row.get(1)?,
                    edge_type: row.get(2)?,
                });
            }
            Ok(edges)
        }
    }

    fn get_document_optional(&self, collection: &str, id: &str) -> Result<Option<Document>> {
        let mut stmt = self
            .conn()
            .prepare("SELECT id, data FROM _documents WHERE collection = ?1 AND id = ?2")?;

        let mut rows = stmt.query(params![collection, id])?;

        if let Some(row) = rows.next()? {
            let id: String = row.get(0)?;
            let data_str: String = row.get(1)?;
            let data: serde_json::Value = serde_json::from_str(&data_str)?;
            Ok(Some(Document { id, data }))
        } else {
            Ok(None)
        }
    }
}
