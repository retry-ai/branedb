use crate::Result;
use rusqlite::params;
use std::collections::HashMap;

use crate::storage::Storage;

impl Storage {
    /// Compute PageRank for all nodes in a collection
    pub fn compute_pagerank(&self, collection: &str, damping: f64, iterations: u32) -> Result<()> {
        // Get all nodes (documents)
        let mut stmt = self
            .conn()
            .prepare("SELECT id FROM _documents WHERE collection = ?1")?;
        let mut rows = stmt.query(params![collection])?;

        let mut nodes: Vec<String> = Vec::new();
        while let Some(row) = rows.next()? {
            nodes.push(row.get(0)?);
        }

        if nodes.is_empty() {
            return Ok(());
        }

        let n = nodes.len();
        let node_to_idx: HashMap<String, usize> = nodes
            .iter()
            .enumerate()
            .map(|(i, id)| (id.clone(), i))
            .collect();

        // Build adjacency list (outbound edges)
        let mut outbound: Vec<Vec<usize>> = vec![Vec::new(); n];
        let mut inbound: Vec<Vec<usize>> = vec![Vec::new(); n];

        let mut edge_stmt = self
            .conn()
            .prepare("SELECT source, target FROM _edges WHERE collection = ?1")?;
        let mut edge_rows = edge_stmt.query(params![collection])?;

        while let Some(row) = edge_rows.next()? {
            let source: String = row.get(0)?;
            let target: String = row.get(1)?;

            if let (Some(&src_idx), Some(&tgt_idx)) =
                (node_to_idx.get(&source), node_to_idx.get(&target))
            {
                outbound[src_idx].push(tgt_idx);
                inbound[tgt_idx].push(src_idx);
            }
        }

        // Initialize ranks
        let initial_rank = 1.0 / n as f64;
        let mut ranks: Vec<f64> = vec![initial_rank; n];
        let mut new_ranks: Vec<f64> = vec![0.0; n];

        // Power iteration
        let teleport = (1.0 - damping) / n as f64;

        for _ in 0..iterations {
            // Handle dangling nodes (no outbound edges)
            let dangling_sum: f64 = nodes
                .iter()
                .enumerate()
                .filter(|(i, _)| outbound[*i].is_empty())
                .map(|(i, _)| ranks[i])
                .sum();
            let dangling_contribution = damping * dangling_sum / n as f64;

            for i in 0..n {
                let mut sum = 0.0;
                for &j in &inbound[i] {
                    let out_degree = outbound[j].len();
                    if out_degree > 0 {
                        sum += ranks[j] / out_degree as f64;
                    }
                }
                new_ranks[i] = teleport + damping * sum + dangling_contribution;
            }

            std::mem::swap(&mut ranks, &mut new_ranks);
        }

        // Store ranks in database
        let now = chrono::Utc::now().timestamp();

        // Replace the stored ranks atomically: the DELETE and the per-node
        // INSERTs must not be observable half-applied (some nodes ranked, others
        // missing) if an insert fails partway through.
        self.in_transaction(|s| {
            // Clear old ranks
            s.conn().execute(
                "DELETE FROM _pagerank WHERE collection = ?1",
                params![collection],
            )?;

            // Insert new ranks
            let mut insert_stmt = s.conn().prepare(
                "INSERT INTO _pagerank (collection, doc_id, rank, computed_at) VALUES (?1, ?2, ?3, ?4)",
            )?;

            for (i, node_id) in nodes.iter().enumerate() {
                insert_stmt.execute(params![collection, node_id, ranks[i], now])?;
            }

            Ok(())
        })
    }

    /// Get PageRank for a specific node
    pub fn get_pagerank(&self, collection: &str, doc_id: &str) -> Result<Option<f64>> {
        let result: std::result::Result<f64, _> = self.conn().query_row(
            "SELECT rank FROM _pagerank WHERE collection = ?1 AND doc_id = ?2",
            params![collection, doc_id],
            |row| row.get(0),
        );

        match result {
            Ok(rank) => Ok(Some(rank)),
            Err(rusqlite::Error::QueryReturnedNoRows) => Ok(None),
            Err(e) => Err(e.into()),
        }
    }

    /// Get top nodes by PageRank
    pub fn top_by_pagerank(&self, collection: &str, limit: usize) -> Result<Vec<(String, f64)>> {
        let mut stmt = self.conn().prepare(
            "SELECT doc_id, rank FROM _pagerank 
             WHERE collection = ?1 
             ORDER BY rank DESC 
             LIMIT ?2",
        )?;

        let mut results = Vec::new();
        let mut rows = stmt.query(params![collection, limit as i64])?;

        while let Some(row) = rows.next()? {
            results.push((row.get(0)?, row.get(1)?));
        }

        Ok(results)
    }
}
