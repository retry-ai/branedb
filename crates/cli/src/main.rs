//! BraneDB command-line query tool.
//!
//! A thin, scriptable front-end over `branedb-core` that mirrors the temporal
//! and graph queries the REST server exposes — so an agent (or a shell) can
//! reach `expand`, `expand-with-history`, `timeline`, `delta`, `ghosts` and
//! friends without standing up the server. Every subcommand prints JSON to
//! stdout (one structured value), making it easy to pipe into `jq`.

use branedb_core::{
    Brane, ExpandOptions, ExpandWithHistoryOptions, Result as BraneResult, SearchOptions,
};
use clap::{Parser, Subcommand};
use serde_json::{json, Value};

#[derive(Parser)]
#[command(
    name = "branedb",
    version,
    about = "Query a BraneDB database from the command line",
    long_about = "Scriptable front-end over branedb-core. Mirrors the server's \
                  temporal + graph queries; emits JSON on stdout."
)]
struct Cli {
    /// Path to the BraneDB database file.
    #[arg(
        short,
        long,
        env = "BRANEDB_DB",
        default_value = "data.db",
        global = true
    )]
    db: String,

    /// Pretty-print the JSON output.
    #[arg(long, global = true)]
    pretty: bool,

    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// List all collections in the database.
    Collections,

    /// Full-text search within a collection.
    Search {
        collection: String,
        query: String,
        /// Typesense-style filter, e.g. 'type:function && lang:rust'.
        #[arg(long)]
        filter: Option<String>,
        /// Sort spec, e.g. 'name:asc', '_score:desc', '_rank:desc'.
        #[arg(long)]
        sort: Option<String>,
        #[arg(long, default_value_t = 10)]
        limit: usize,
    },

    /// Fetch a single document by id.
    Get { collection: String, id: String },

    /// Expand the graph neighborhood from one or more seed ids (current state).
    Expand {
        collection: String,
        #[arg(required = true)]
        seeds: Vec<String>,
        #[arg(long, default_value_t = 1)]
        depth: usize,
        /// Restrict to these edge types (repeatable).
        #[arg(long = "edge-type")]
        edge_types: Vec<String>,
        #[arg(long)]
        max_nodes: Option<usize>,
    },

    /// Expand with temporal history: blast radius + how nodes changed + ghosts,
    /// in one call. This is the query grep/git cannot do.
    History {
        collection: String,
        #[arg(required = true)]
        seeds: Vec<String>,
        #[arg(long, default_value_t = 2)]
        depth: usize,
        #[arg(long = "edge-type")]
        edge_types: Vec<String>,
        #[arg(long)]
        max_nodes: Option<usize>,
        /// Include deleted-but-related (ghost) nodes.
        #[arg(long)]
        ghosts: bool,
        /// Include per-snapshot delta details.
        #[arg(long)]
        deltas: bool,
    },

    /// Show the change timeline of a single entity across snapshots.
    Timeline {
        collection: String,
        doc_id: String,
        /// Include the full document data at each step.
        #[arg(long)]
        data: bool,
    },

    /// Diff two snapshots (created / modified / deleted).
    Delta {
        collection: String,
        from: String,
        to: String,
    },

    /// List snapshots for a collection (newest first).
    Snapshots {
        collection: String,
        #[arg(long, default_value_t = 20)]
        limit: usize,
        #[arg(long, default_value_t = 0)]
        offset: usize,
    },

    /// List ghost (deleted-but-queryable) nodes, optionally only those related
    /// to given seeds.
    Ghosts {
        collection: String,
        /// Only ghosts linked to these seed ids (repeatable).
        #[arg(long = "related")]
        related: Vec<String>,
    },

    /// Top entities by PageRank (graph importance).
    Pagerank {
        collection: String,
        #[arg(long, default_value_t = 10)]
        limit: usize,
    },
}

/// Empty vec -> None, so an unspecified `--edge-type` means "all edge types".
fn opt_vec(v: Vec<String>) -> Option<Vec<String>> {
    if v.is_empty() {
        None
    } else {
        Some(v)
    }
}

fn run(cli: &Cli) -> BraneResult<Value> {
    let db = Brane::open(&cli.db)?;
    let out = match &cli.command {
        Command::Collections => serde_json::to_value(db.list_collections()?)?,

        Command::Search {
            collection,
            query,
            filter,
            sort,
            limit,
        } => {
            let opts = SearchOptions {
                filter_by: filter.clone(),
                sort_by: sort.clone(),
                limit: Some(*limit),
                ..Default::default()
            };
            serde_json::to_value(db.search(collection, query, opts)?)?
        }

        Command::Get { collection, id } => serde_json::to_value(db.get_document(collection, id)?)?,

        Command::Expand {
            collection,
            seeds,
            depth,
            edge_types,
            max_nodes,
        } => {
            let opts = ExpandOptions {
                depth: *depth,
                edge_types: opt_vec(edge_types.clone()),
                max_nodes: *max_nodes,
            };
            serde_json::to_value(db.expand(collection, seeds, opts)?)?
        }

        Command::History {
            collection,
            seeds,
            depth,
            edge_types,
            max_nodes,
            ghosts,
            deltas,
        } => {
            let opts = ExpandWithHistoryOptions {
                depth: *depth,
                edge_types: opt_vec(edge_types.clone()),
                max_nodes: *max_nodes,
                snapshot_range: None,
                include_ghosts: *ghosts,
                include_deltas: *deltas,
            };
            serde_json::to_value(db.expand_with_history(collection, seeds, &opts)?)?
        }

        Command::Timeline {
            collection,
            doc_id,
            data,
        } => serde_json::to_value(db.get_timeline(collection, doc_id, *data)?)?,

        Command::Delta {
            collection,
            from,
            to,
        } => serde_json::to_value(db.get_delta(collection, from, to)?)?,

        Command::Snapshots {
            collection,
            limit,
            offset,
        } => serde_json::to_value(db.list_snapshots(collection, None, *limit, *offset)?)?,

        Command::Ghosts {
            collection,
            related,
        } => {
            let ghosts = if related.is_empty() {
                db.get_ghost_nodes(collection)?
            } else {
                db.get_related_ghosts(collection, related)?
            };
            serde_json::to_value(ghosts)?
        }

        Command::Pagerank { collection, limit } => {
            let top: Vec<Value> = db
                .top_by_pagerank(collection, *limit)?
                .into_iter()
                .map(|(id, score)| json!({ "id": id, "score": score }))
                .collect();
            Value::Array(top)
        }
    };
    Ok(out)
}

fn main() {
    let cli = Cli::parse();
    match run(&cli) {
        Ok(value) => {
            let rendered = if cli.pretty {
                serde_json::to_string_pretty(&value)
            } else {
                serde_json::to_string(&value)
            };
            match rendered {
                Ok(s) => println!("{s}"),
                Err(e) => {
                    eprintln!("error: failed to render output: {e}");
                    std::process::exit(1);
                }
            }
        }
        Err(e) => {
            eprintln!("error: {e}");
            std::process::exit(1);
        }
    }
}
