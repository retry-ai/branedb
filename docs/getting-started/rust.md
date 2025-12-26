---
title: Rust Quick Start
description: Use BraneDB in your Rust project
---

# Rust Quick Start

## Installation

Add to your `Cargo.toml`:

```toml
[dependencies]
branedb = "0.1"
```

## Basic Usage

### Open a Database

```rust
use branedb::{Brane, Document, CollectionSchema, SearchOptions};

fn main() -> branedb::Result<()> {
    // File-based database
    let db = Brane::open("./data.db")?;
    
    // In-memory database
    let mem_db = Brane::open(":memory:")?;
    
    Ok(())
}
```

### Create a Collection

```rust
use branedb::CollectionSchema;

db.create_collection(CollectionSchema {
    name: "entities".to_string(),
    fields: vec![],
})?;
```

### Insert Documents

```rust
use branedb::Document;
use serde_json::json;

// Simple document
db.insert_document("entities", Document {
    id: "company:1".to_string(),
    data: json!({
        "name": "Acme Oy",
        "type": "company",
        "status": "active"
    }),
})?;

// Document with edges (auto-extracted from arrays)
db.insert_document("entities", Document {
    id: "company:2".to_string(),
    data: json!({
        "name": "Globex Corp",
        "type": "company",
        "owns": ["domain:1", "domain:2"]
    }),
})?;
```

### Search

```rust
use branedb::SearchOptions;

// Basic search
let results = db.search("entities", "globex", SearchOptions::default())?;

println!("Found {} in {}ms", results.found, results.search_time_ms);

for hit in results.hits {
    println!("{}: {} (score: {})", hit.id, hit.document["name"], hit.score);
}
```

### Search with Options

```rust
let results = db.search("entities", "company", SearchOptions {
    filter_by: Some("type:company && status:active".to_string()),
    sort_by: Some("name:asc".to_string()),
    limit: Some(10),
    offset: Some(0),
    ..Default::default()
})?;
```

### Graph Expansion

```rust
use branedb::ExpandOptions;

let graph = db.expand(
    "entities",
    &["company:2".to_string()],
    ExpandOptions {
        depth: 2,
        edge_types: Some(vec!["owns".to_string()]),
        max_nodes: Some(100),
    },
)?;

println!("{} nodes, {} edges", graph.nodes.len(), graph.edges.len());
```

### Path Patterns

```rust
// Find all DNS records owned by a company
let result = db.traverse(
    "entities",
    &["company:2".to_string()],
    "-owns-> domain -has_dns-> dns",
    None,
)?;

// With filters
let mx_records = db.traverse(
    "entities",
    &["company:2".to_string()],
    "-owns-> domain -has_dns-> dns[record_type:MX]",
    Some(100),
)?;
```

### PageRank

```rust
// Compute PageRank
db.compute_pagerank("entities", Some(0.85), Some(20))?;

// Get top-ranked nodes
let top = db.top_by_pagerank("entities", 10)?;
for (id, rank) in top {
    println!("{}: {:.6}", id, rank);
}

// Get rank for specific node
if let Some(rank) = db.get_pagerank("entities", "domain:1")? {
    println!("domain:1 rank: {:.6}", rank);
}
```

### Facets

```rust
// Get facet counts
let facets = db.facets(
    "entities",
    &["type".to_string(), "status".to_string()],
    None,
)?;

for facet in facets {
    println!("{}:", facet.field);
    for count in facet.counts {
        println!("  {}: {}", count.value, count.count);
    }
}

// With filter
let filtered = db.facets(
    "entities",
    &["status".to_string()],
    Some("type:company"),
)?;
```

## Complete Example

```rust
use branedb::{Brane, Document, CollectionSchema, SearchOptions, ExpandOptions};
use serde_json::json;

fn main() -> branedb::Result<()> {
    let db = Brane::open("./companies.db")?;

    // Setup
    db.create_collection(CollectionSchema {
        name: "entities".to_string(),
        fields: vec![],
    })?;

    // Insert data
    db.insert_document("entities", Document {
        id: "company:acme".to_string(),
        data: json!({
            "name": "Acme Oy",
            "type": "company",
            "status": "active",
            "owns": ["domain:acme.fi"],
            "classified_as": ["tol:62010"]
        }),
    })?;

    db.insert_document("entities", Document {
        id: "domain:acme.fi".to_string(),
        data: json!({
            "name": "acme.fi",
            "type": "domain"
        }),
    })?;

    // Search
    let results = db.search("entities", "acme", SearchOptions {
        filter_by: Some("type:company".to_string()),
        ..Default::default()
    })?;

    println!("Found {} companies", results.found);

    // Graph expansion
    let graph = db.expand(
        "entities",
        &["company:acme".to_string()],
        ExpandOptions { depth: 2, ..Default::default() },
    )?;

    println!("{} nodes in graph", graph.nodes.len());

    // PageRank
    db.compute_pagerank("entities", None, None)?;
    let top = db.top_by_pagerank("entities", 5)?;
    
    println!("Top by PageRank:");
    for (id, rank) in top {
        println!("  {}: {:.4}", id, rank);
    }

    Ok(())
}
```

## Next Steps

- [API Reference](/api/rust) — Complete Rust API
- [Filter Syntax](/reference/filter-syntax) — Filter grammar
- [Path Patterns](/concepts/path-patterns) — Graph traversal
