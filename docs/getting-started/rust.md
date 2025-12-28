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

### Open with Configuration (Builder Pattern)

For advanced use cases, use the builder pattern to configure caching and performance:

```rust
use branedb::{Brane, StorageConfig};

fn main() -> branedb::Result<()> {
    // Use the builder with a preset
    let db = Brane::builder()
        .path("./data.db")
        .performance_optimized()  // or .memory_optimized()
        .build()?;

    // Or configure individual settings
    let custom_db = Brane::builder()
        .path("./data.db")
        .cache_size(50_000)              // Document cache size (default: 10,000)
        .snapshot_chain_cache_size(5_000) // Snapshot chain cache (default: 1,000)
        .caching_enabled(true)            // Enable/disable caching (default: true)
        .wal_mode(true)                   // WAL mode for concurrency (default: true)
        .build()?;

    // In-memory with builder
    let mem_db = Brane::builder()
        .in_memory()
        .build()?;

    Ok(())
}

// Presets:
// - memory_optimized(): 5K doc cache, 500 snapshot cache (lower memory)
// - performance_optimized(): 50K doc cache, 5K snapshot cache (faster queries)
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

### Bulk Import

For importing many documents efficiently:

```rust
use branedb::{Brane, Document, BulkImportOptions, BulkImportResult};
use serde_json::json;

let docs = vec![
    Document { id: "company:1".into(), data: json!({"name": "Acme"}) },
    Document { id: "company:2".into(), data: json!({"name": "Globex"}) },
];

let options = BulkImportOptions {
    batch_size: 1000,        // Documents per transaction (default: 1000)
    continue_on_error: true, // Continue on failures (default: true)
    return_errors: true,     // Include error details (default: true)
};

// Bulk insert (fails on duplicates)
let result = db.bulk_insert_documents("entities", docs.clone(), &options)?;
println!("Imported {} in {}ms", result.imported, result.import_time_ms);

// Bulk upsert (inserts or updates)
let result = db.bulk_upsert_documents("entities", docs, &options)?;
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

## Temporal Features (Versioning)

BraneDB supports tracking changes over time with snapshots:

```rust
use branedb::{Brane, CommitSnapshotOptions};

// Enable temporal features for a collection
db.enable_temporal("entities")?;

// Commit a snapshot to capture the current state
let snapshot_id = db.commit_snapshot("entities", &CommitSnapshotOptions {
    name: Some("Q4 2024 Update".to_string()),
    description: Some("End of quarter data refresh".to_string()),
    ..Default::default()
})?;

// Query historical data
if let Some(old_doc) = db.get_document_at("entities", "company:acme", &snapshot_id)? {
    println!("Historical data: {:?}", old_doc);
}

// Get change timeline for an entity
let timeline = db.get_timeline("entities", "company:acme", true)?;

// Compare changes between snapshots
let head = db.get_head_snapshot("entities")?;
let delta = db.get_delta("entities", &head.id, &snapshot_id)?;
println!("Changes: {} created, {} modified", delta.summary.created, delta.summary.modified);

// List all snapshots
let snapshots = db.list_snapshots("entities", None, 100, 0)?;
```

## Cache Management

Monitor and control caching for debugging or memory management:

```rust
// Get cache statistics
let stats = db.cache_stats();
println!("Document cache: {} entries", stats.document_cache_size);
println!("Snapshot cache: {} entries", stats.snapshot_chain_cache_size);

// Clear all caches (forces reload from disk)
db.clear_cache();

// Invalidate specific entries
db.invalidate_document_cache("entities", "company:acme");
db.invalidate_snapshot_chains("entities");
```

## Next Steps

- [Core Concepts](/concepts) — Documents, search, graph, and more
- [Filter Syntax](/reference/filter-syntax) — Complete filter grammar
- [Path Patterns](/concepts/path-patterns) — Graph traversal syntax
- [REST API Reference](/api/rest) — HTTP endpoint documentation
