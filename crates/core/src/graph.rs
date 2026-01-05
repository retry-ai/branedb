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

/// Direction for tree traversal
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum TraverseDirection {
    /// Traverse up to root (follow parent references)
    ToRoot,
    /// Traverse down to leaves (find children)
    ToLeaves,
    /// Traverse both directions
    Both,
}

impl Default for TraverseDirection {
    fn default() -> Self {
        TraverseDirection::Both
    }
}

/// Options for tree traversal operations
#[derive(Debug, Clone)]
pub struct TreeTraverseOptions {
    /// Direction to traverse
    pub direction: TraverseDirection,
    /// Field name containing parent reference (e.g., "parent")
    pub parent_field: String,
    /// Maximum depth to traverse (None = unlimited)
    pub max_depth: Option<usize>,
    /// Maximum nodes to return
    pub max_nodes: Option<usize>,
}

impl Default for TreeTraverseOptions {
    fn default() -> Self {
        TreeTraverseOptions {
            direction: TraverseDirection::Both,
            parent_field: "parent".to_string(),
            max_depth: Some(100),
            max_nodes: Some(1000),
        }
    }
}

/// Result of tree traversal containing nodes and parent-child edges
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TreeResult {
    pub nodes: Vec<GraphNode>,
    pub edges: Vec<Edge>,
    /// Path from seed to root (only for ToRoot direction with single seed)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub root_path: Option<Vec<String>>,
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

    /// Traverse a tree structure following parent field references
    ///
    /// This traverses documents that form a tree via a parent reference field.
    /// Useful for hierarchical data like TOL classification trees.
    ///
    /// - `to_root`: follows parent references upward until root (parent is null/missing)
    /// - `to_leaves`: finds all descendants by searching for nodes with matching parent
    /// - `both`: combines both directions
    pub fn tree_traverse(
        &self,
        collection: &str,
        seed_ids: &[String],
        options: &TreeTraverseOptions,
    ) -> Result<TreeResult> {
        let max_nodes = options.max_nodes.unwrap_or(1000);
        let max_depth = options.max_depth.unwrap_or(100);

        let mut visited: HashSet<String> = HashSet::new();
        let mut node_depths: HashMap<String, usize> = HashMap::new();
        let mut edges: Vec<Edge> = Vec::new();
        let mut root_path: Option<Vec<String>> = None;

        // Initialize with seeds
        for id in seed_ids {
            visited.insert(id.clone());
            node_depths.insert(id.clone(), 0);
        }

        // Traverse to root (follow parent references up)
        if options.direction == TraverseDirection::ToRoot
            || options.direction == TraverseDirection::Both
        {
            let path = self.traverse_to_root(
                collection,
                seed_ids,
                &options.parent_field,
                max_depth,
                max_nodes,
                &mut visited,
                &mut node_depths,
                &mut edges,
            )?;

            // Only set root_path for single seed ToRoot traversal
            if seed_ids.len() == 1 && options.direction == TraverseDirection::ToRoot {
                root_path = Some(path);
            }
        }

        // Traverse to leaves (find children)
        if options.direction == TraverseDirection::ToLeaves
            || options.direction == TraverseDirection::Both
        {
            self.traverse_to_leaves(
                collection,
                seed_ids,
                &options.parent_field,
                max_depth,
                max_nodes,
                &mut visited,
                &mut node_depths,
                &mut edges,
            )?;
        }

        // Load all documents
        let doc_map = self.get_documents_batch(collection, &visited)?;

        // Build nodes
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

        Ok(TreeResult {
            nodes,
            edges,
            root_path,
        })
    }

    /// Traverse up to root by following parent field references
    #[allow(clippy::too_many_arguments)]
    fn traverse_to_root(
        &self,
        collection: &str,
        seed_ids: &[String],
        parent_field: &str,
        max_depth: usize,
        max_nodes: usize,
        visited: &mut HashSet<String>,
        node_depths: &mut HashMap<String, usize>,
        edges: &mut Vec<Edge>,
    ) -> Result<Vec<String>> {
        let mut path = seed_ids.to_vec();
        let mut frontier: Vec<String> = seed_ids.to_vec();

        eprintln!(
            "[tree_traverse_to_root] Starting: seeds={:?}, parent_field={}, max_depth={}",
            seed_ids, parent_field, max_depth
        );

        for depth in 0..max_depth {
            if frontier.is_empty() || visited.len() >= max_nodes {
                eprintln!(
                    "[tree_traverse_to_root] Stopping at depth {}: frontier_empty={}, visited={}",
                    depth,
                    frontier.is_empty(),
                    visited.len()
                );
                break;
            }

            eprintln!(
                "[tree_traverse_to_root] Depth {}: frontier={:?}",
                depth, frontier
            );

            // Load documents for frontier to get parent references
            let frontier_set: HashSet<String> = frontier.iter().cloned().collect();
            let docs = self.get_documents_batch(collection, &frontier_set)?;

            eprintln!(
                "[tree_traverse_to_root] Loaded {} docs for {} frontier nodes",
                docs.len(),
                frontier_set.len()
            );

            let mut next_frontier = Vec::new();

            for node_id in &frontier {
                if let Some(doc) = docs.get(node_id) {
                    // Get parent ID from the parent field
                    // Support both string fields ("parent": "tol:123") and
                    // array fields ("child_of": ["tol:123"])
                    let field_value = doc.data.get(parent_field);
                    eprintln!(
                        "[tree_traverse_to_root] Node {}: field '{}' = {:?}",
                        node_id, parent_field, field_value
                    );

                    let parent_id: Option<String> = field_value.and_then(|v| {
                            // If it's a string, use it directly
                            if let Some(s) = v.as_str() {
                                if !s.is_empty() {
                                    return Some(s.to_string());
                                }
                            }
                            // If it's an array, take the first element
                            if let Some(arr) = v.as_array() {
                                if let Some(first) = arr.first() {
                                    if let Some(s) = first.as_str() {
                                        if !s.is_empty() {
                                            return Some(s.to_string());
                                        }
                                    }
                                }
                            }
                            None
                        });

                    eprintln!(
                        "[tree_traverse_to_root] Node {}: extracted parent_id = {:?}",
                        node_id, parent_id
                    );

                    if let Some(parent_id) = parent_id {
                        eprintln!(
                            "[tree_traverse_to_root] Adding edge {} -> {} and parent to frontier",
                            node_id, parent_id
                        );
                        // Add edge from child to parent
                        edges.push(Edge {
                            source: node_id.clone(),
                            target: parent_id.clone(),
                            edge_type: parent_field.to_string(),
                        });

                        // Add parent to frontier if not visited
                        if visited.insert(parent_id.clone()) {
                            node_depths.insert(parent_id.clone(), depth + 1);
                            next_frontier.push(parent_id.clone());
                            path.push(parent_id);
                        }
                    }
                } else {
                    eprintln!(
                        "[tree_traverse_to_root] No document found for node {}",
                        node_id
                    );
                }
            }

            frontier = next_frontier;
        }

        Ok(path)
    }

    /// Traverse down to leaves by finding nodes that reference seeds as parent
    #[allow(clippy::too_many_arguments)]
    fn traverse_to_leaves(
        &self,
        collection: &str,
        seed_ids: &[String],
        parent_field: &str,
        max_depth: usize,
        max_nodes: usize,
        visited: &mut HashSet<String>,
        node_depths: &mut HashMap<String, usize>,
        edges: &mut Vec<Edge>,
    ) -> Result<()> {
        let mut frontier: Vec<String> = seed_ids.to_vec();

        for depth in 0..max_depth {
            if frontier.is_empty() || visited.len() >= max_nodes {
                break;
            }

            // Find all children of frontier nodes
            let children = self.find_children_batch(collection, &frontier, parent_field)?;

            let mut next_frontier = Vec::new();

            for (parent_id, child_ids) in children {
                for child_id in child_ids {
                    // Add edge from child to parent
                    edges.push(Edge {
                        source: child_id.clone(),
                        target: parent_id.clone(),
                        edge_type: "parent".to_string(),
                    });

                    // Add child to frontier if not visited
                    if visited.insert(child_id.clone()) {
                        node_depths.insert(child_id.clone(), depth + 1);
                        next_frontier.push(child_id);

                        if visited.len() >= max_nodes {
                            break;
                        }
                    }
                }

                if visited.len() >= max_nodes {
                    break;
                }
            }

            frontier = next_frontier;
        }

        Ok(())
    }

    /// Find all documents that have a given parent ID
    /// Supports both string fields ("parent": "tol:123") and array fields ("child_of": ["tol:123"])
    fn find_children_batch(
        &self,
        collection: &str,
        parent_ids: &[String],
        parent_field: &str,
    ) -> Result<HashMap<String, Vec<String>>> {
        if parent_ids.is_empty() {
            return Ok(HashMap::new());
        }

        let mut children: HashMap<String, Vec<String>> = HashMap::new();

        // First try: simple string field match
        let placeholders: String = (0..parent_ids.len())
            .map(|i| format!("?{}", i + 2))
            .collect::<Vec<_>>()
            .join(",");

        let sql_string = format!(
            "SELECT id, json_extract(data, '$.{}') as parent_id
             FROM _documents
             WHERE collection = ?1
             AND json_type(data, '$.{}') = 'text'
             AND json_extract(data, '$.{}') IN ({})",
            parent_field, parent_field, parent_field, placeholders
        );

        let mut params: Vec<String> = vec![collection.to_string()];
        params.extend(parent_ids.iter().cloned());

        let mut stmt = self.conn().prepare(&sql_string)?;
        let mut rows = stmt.query(rusqlite::params_from_iter(params.iter()))?;

        while let Some(row) = rows.next()? {
            let child_id: String = row.get(0)?;
            let parent_id: String = row.get(1)?;

            children
                .entry(parent_id)
                .or_insert_with(Vec::new)
                .push(child_id);
        }

        // Second try: array field match (e.g., child_of: ["tol:123"])
        // Use json_each to iterate array elements
        let sql_array = format!(
            "SELECT d.id, j.value as parent_id
             FROM _documents d, json_each(d.data, '$.{}') j
             WHERE d.collection = ?1
             AND json_type(d.data, '$.{}') = 'array'
             AND j.value IN ({})",
            parent_field, parent_field, placeholders
        );

        let mut stmt2 = self.conn().prepare(&sql_array)?;
        let mut rows2 = stmt2.query(rusqlite::params_from_iter(params.iter()))?;

        while let Some(row) = rows2.next()? {
            let child_id: String = row.get(0)?;
            let parent_id: String = row.get(1)?;

            children
                .entry(parent_id)
                .or_insert_with(Vec::new)
                .push(child_id);
        }

        Ok(children)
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
