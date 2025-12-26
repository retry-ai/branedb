use crate::filter::FilterOp;
use crate::graph::Edge;
use crate::Result;
use rusqlite::params;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::{HashMap, HashSet, VecDeque};

use crate::storage::Storage;

/// Direction of edge traversal
#[derive(Debug, Clone, PartialEq)]
pub enum Direction {
    Outbound, // -edge->
    Inbound,  // <-edge-
}

/// A single step in a path pattern
#[derive(Debug, Clone)]
pub struct PathStep {
    pub direction: Direction,
    pub edge_type: String,
    pub recursive: bool, // * or +
    pub min_hops: usize, // 0 for *, 1 for +
    pub max_hops: Option<usize>,
    pub target_filter: Option<String>, // [type:domain && status:active]
}

/// A complete path pattern
#[derive(Debug, Clone)]
pub struct PathPattern {
    pub steps: Vec<PathStep>,
}

/// A node in the path result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PathNode {
    pub id: String,
    pub document: Option<Value>,
    pub depth: usize,
    pub path: Vec<String>, // IDs of nodes leading here
}

/// Result of path traversal
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PathResult {
    pub nodes: Vec<PathNode>,
    pub edges: Vec<Edge>,
}

impl PathPattern {
    /// Parse a path pattern string
    /// Examples:
    ///   "-owns-> domain"
    ///   "-owns-> domain -has_dns-> dns[type:MX]"
    ///   "<-child_of-* tol"
    ///   "-owns->* domain"
    pub fn parse(input: &str) -> Result<Self> {
        let mut steps = Vec::new();
        let input = input.trim();

        if input.is_empty() {
            return Ok(PathPattern { steps });
        }

        let mut remaining = input;

        while !remaining.is_empty() {
            remaining = remaining.trim();

            // Determine direction
            let (direction, after_arrow) = if let Some(rest) = remaining.strip_prefix("<-") {
                // Inbound: <-edge_type-
                let _end = remaining.find('-').unwrap();
                let edge_end = rest.find('-').ok_or_else(|| {
                    crate::Error::InvalidSchema("Invalid inbound edge syntax".to_string())
                })?;
                let _edge_part = &rest[..edge_end];
                (Direction::Inbound, &rest[edge_end + 1..])
            } else if remaining.starts_with('-') {
                // Outbound: -edge_type->
                (Direction::Outbound, &remaining[1..])
            } else {
                // No more edges, just a final node filter
                break;
            };

            let (edge_type, recursive, min_hops, max_hops, rest) =
                if direction == Direction::Outbound {
                    // Parse: edge_type->  or  edge_type->*  or  edge_type->+
                    let arrow_pos = after_arrow.find("->").ok_or_else(|| {
                        crate::Error::InvalidSchema("Expected -> in path".to_string())
                    })?;
                    let edge_type = after_arrow[..arrow_pos].trim().to_string();
                    let after = &after_arrow[arrow_pos + 2..];

                    // Check for recursion modifier
                    let (recursive, min_hops, max_hops, rest) = if let Some(stripped) = after.strip_prefix('*') {
                        (true, 0, None, stripped)
                    } else if let Some(stripped) = after.strip_prefix('+') {
                        (true, 1, None, stripped)
                    } else {
                        (false, 1, Some(1), after)
                    };

                    (edge_type, recursive, min_hops, max_hops, rest)
                } else {
                    // Inbound already parsed edge_type above
                    let after = after_arrow;
                    let space_pos = after
                        .find(|c: char| c.is_whitespace() || c == '-' || c == '<')
                        .unwrap_or(after.len());
                    let modifier_and_rest = &after[..space_pos];

                    // Re-parse to get edge type from the original
                    let edge_start = remaining.find("<-").unwrap() + 2;
                    let edge_end = remaining[edge_start..].find('-').unwrap() + edge_start;
                    let edge_type = remaining[edge_start..edge_end].trim().to_string();

                    let (recursive, min_hops, max_hops) = if modifier_and_rest.starts_with('*') {
                        (true, 0, None)
                    } else if modifier_and_rest.starts_with('+') {
                        (true, 1, None)
                    } else {
                        (false, 1, Some(1))
                    };

                    (edge_type, recursive, min_hops, max_hops, after)
                };

            // Parse target filter if present
            let rest = rest.trim();
            let (target_filter, remaining_after) = Self::parse_target(rest)?;

            steps.push(PathStep {
                direction,
                edge_type,
                recursive,
                min_hops,
                max_hops,
                target_filter,
            });

            remaining = remaining_after;
        }

        Ok(PathPattern { steps })
    }

    fn parse_target(input: &str) -> Result<(Option<String>, &str)> {
        let input = input.trim();

        if input.is_empty() {
            return Ok((None, ""));
        }

        // Check if we hit another edge
        if input.starts_with('-') || input.starts_with('<') {
            return Ok((None, input));
        }

        // Find node type and optional filter
        let mut end = input.len();
        for (i, c) in input.char_indices() {
            if c == '-' || c == '<' {
                end = i;
                break;
            }
        }

        let target_part = input[..end].trim();
        let remaining = &input[end..];

        if target_part.is_empty() {
            return Ok((None, remaining));
        }

        // Check for bracket filter: node[field:value]
        if let Some(bracket_start) = target_part.find('[') {
            if target_part.ends_with(']') {
                let node_type = &target_part[..bracket_start];
                let filter_content = &target_part[bracket_start + 1..target_part.len() - 1];

                // Combine node type filter with bracket filter
                let filter = if !node_type.is_empty() {
                    format!("type:{} && {}", node_type, filter_content)
                } else {
                    filter_content.to_string()
                };

                return Ok((Some(filter), remaining));
            }
        }

        // Just a node type filter
        if !target_part.is_empty() {
            return Ok((Some(format!("type:{}", target_part)), remaining));
        }

        Ok((None, remaining))
    }
}

impl Storage {
    /// Execute a path pattern starting from seed nodes
    pub fn traverse_path(
        &self,
        collection: &str,
        seeds: &[String],
        pattern: &PathPattern,
        max_results: usize,
    ) -> Result<PathResult> {
        let mut all_nodes: HashMap<String, PathNode> = HashMap::new();
        let mut all_edges: Vec<Edge> = Vec::new();
        let mut seen_edges: HashSet<(String, String, String)> = HashSet::new();

        // Initialize with seeds
        for seed_id in seeds {
            if let Ok(doc) = self.get_document(collection, seed_id) {
                all_nodes.insert(
                    seed_id.clone(),
                    PathNode {
                        id: seed_id.clone(),
                        document: Some(doc.data),
                        depth: 0,
                        path: vec![seed_id.clone()],
                    },
                );
            }
        }

        // Execute each step
        let mut current_ids: Vec<String> = seeds.to_vec();

        for (step_idx, step) in pattern.steps.iter().enumerate() {
            let mut next_ids: Vec<String> = Vec::new();

            if step.recursive {
                // BFS for recursive patterns
                let mut queue: VecDeque<(String, usize, Vec<String>)> = VecDeque::new();
                let mut visited: HashSet<String> = HashSet::new();

                for id in &current_ids {
                    queue.push_back((id.clone(), 0, vec![id.clone()]));
                    visited.insert(id.clone());
                }

                while let Some((node_id, hops, path)) = queue.pop_front() {
                    if all_nodes.len() >= max_results {
                        break;
                    }

                    // Get adjacent nodes
                    let adjacent =
                        self.get_adjacent(collection, &node_id, &step.direction, &step.edge_type)?;

                    for (target_id, edge) in adjacent {
                        // Add edge
                        let edge_key = (
                            edge.source.clone(),
                            edge.target.clone(),
                            edge.edge_type.clone(),
                        );
                        if !seen_edges.contains(&edge_key) {
                            seen_edges.insert(edge_key);
                            all_edges.push(edge);
                        }

                        // Check filter
                        if let Some(ref filter_str) = step.target_filter {
                            let filter =
                                FilterOp::parse(filter_str).map_err(crate::Error::InvalidSchema)?;
                            if let Ok(doc) = self.get_document(collection, &target_id) {
                                if !filter.matches(&doc.data) {
                                    continue;
                                }
                            }
                        }

                        let new_hops = hops + 1;
                        let mut new_path = path.clone();
                        new_path.push(target_id.clone());

                        // Check hop constraints
                        if new_hops >= step.min_hops {
                            // This is a valid result
                            if !all_nodes.contains_key(&target_id) {
                                if let Ok(doc) = self.get_document(collection, &target_id) {
                                    all_nodes.insert(
                                        target_id.clone(),
                                        PathNode {
                                            id: target_id.clone(),
                                            document: Some(doc.data),
                                            depth: step_idx + 1,
                                            path: new_path.clone(),
                                        },
                                    );
                                }
                            }
                            next_ids.push(target_id.clone());
                        }

                        // Continue BFS if under max hops
                        if step.max_hops.is_none_or(|max| new_hops < max)
                            && !visited.contains(&target_id)
                        {
                            visited.insert(target_id.clone());
                            queue.push_back((target_id, new_hops, new_path));
                        }
                    }
                }
            } else {
                // Single hop
                for node_id in &current_ids {
                    if all_nodes.len() >= max_results {
                        break;
                    }

                    let adjacent =
                        self.get_adjacent(collection, node_id, &step.direction, &step.edge_type)?;

                    for (target_id, edge) in adjacent {
                        // Add edge
                        let edge_key = (
                            edge.source.clone(),
                            edge.target.clone(),
                            edge.edge_type.clone(),
                        );
                        if !seen_edges.contains(&edge_key) {
                            seen_edges.insert(edge_key);
                            all_edges.push(edge);
                        }

                        // Check filter
                        if let Some(ref filter_str) = step.target_filter {
                            let filter =
                                FilterOp::parse(filter_str).map_err(crate::Error::InvalidSchema)?;
                            if let Ok(doc) = self.get_document(collection, &target_id) {
                                if !filter.matches(&doc.data) {
                                    continue;
                                }
                            }
                        }

                        // Add node
                        if !all_nodes.contains_key(&target_id) {
                            let existing_path = all_nodes
                                .get(node_id)
                                .map(|n| n.path.clone())
                                .unwrap_or_default();
                            let mut new_path = existing_path;
                            new_path.push(target_id.clone());

                            if let Ok(doc) = self.get_document(collection, &target_id) {
                                all_nodes.insert(
                                    target_id.clone(),
                                    PathNode {
                                        id: target_id.clone(),
                                        document: Some(doc.data),
                                        depth: step_idx + 1,
                                        path: new_path,
                                    },
                                );
                            }
                        }

                        next_ids.push(target_id);
                    }
                }
            }

            current_ids = next_ids;

            if current_ids.is_empty() {
                break;
            }
        }

        let nodes: Vec<PathNode> = all_nodes.into_values().collect();

        Ok(PathResult {
            nodes,
            edges: all_edges,
        })
    }

    fn get_adjacent(
        &self,
        collection: &str,
        node_id: &str,
        direction: &Direction,
        edge_type: &str,
    ) -> Result<Vec<(String, Edge)>> {
        let mut results = Vec::new();

        match direction {
            Direction::Outbound => {
                let mut stmt = self.conn().prepare(
                    "SELECT target FROM _edges WHERE collection = ?1 AND source = ?2 AND edge_type = ?3"
                )?;
                let mut rows = stmt.query(params![collection, node_id, edge_type])?;

                while let Some(row) = rows.next()? {
                    let target: String = row.get(0)?;
                    results.push((
                        target.clone(),
                        Edge {
                            source: node_id.to_string(),
                            target,
                            edge_type: edge_type.to_string(),
                        },
                    ));
                }
            }
            Direction::Inbound => {
                let mut stmt = self.conn().prepare(
                    "SELECT source FROM _edges WHERE collection = ?1 AND target = ?2 AND edge_type = ?3"
                )?;
                let mut rows = stmt.query(params![collection, node_id, edge_type])?;

                while let Some(row) = rows.next()? {
                    let source: String = row.get(0)?;
                    results.push((
                        source.clone(),
                        Edge {
                            source,
                            target: node_id.to_string(),
                            edge_type: edge_type.to_string(),
                        },
                    ));
                }
            }
        }

        Ok(results)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_simple_outbound() {
        let pattern = PathPattern::parse("-owns-> domain").unwrap();
        assert_eq!(pattern.steps.len(), 1);
        assert_eq!(pattern.steps[0].edge_type, "owns");
        assert_eq!(pattern.steps[0].direction, Direction::Outbound);
        assert!(!pattern.steps[0].recursive);
    }

    #[test]
    fn test_parse_chain() {
        let pattern = PathPattern::parse("-owns-> domain -has_dns-> dns").unwrap();
        assert_eq!(pattern.steps.len(), 2);
        assert_eq!(pattern.steps[0].edge_type, "owns");
        assert_eq!(pattern.steps[1].edge_type, "has_dns");
    }

    #[test]
    fn test_parse_recursive() {
        let pattern = PathPattern::parse("-child_of->* tol").unwrap();
        assert_eq!(pattern.steps.len(), 1);
        assert!(pattern.steps[0].recursive);
        assert_eq!(pattern.steps[0].min_hops, 0);
    }

    #[test]
    fn test_parse_with_filter() {
        let pattern = PathPattern::parse("-has_dns-> dns[record_type:MX]").unwrap();
        assert_eq!(pattern.steps.len(), 1);
        assert!(pattern.steps[0].target_filter.is_some());
    }
}
