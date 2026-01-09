//! Admin UI routes

use axum::{
    extract::{Path, Query, State},
    response::{
        sse::{Event, Sse},
        Html, IntoResponse, Redirect, Response,
    },
    routing::{delete, get, post},
    Json, Router,
};
use chrono::Utc;
use futures::stream::Stream;
use serde::Deserialize;
use serde_json::json;
use std::convert::Infallible;
use tokio_stream::StreamExt as _;
use tower_http::services::ServeDir;

use super::templates::*;
use crate::auth::{Operation, ScopedToken, TokenScope};
use crate::llm::{ChatMessage, ChatRequest, ChatEvent, GeminiClient, ToolCall, ToolResult};
use crate::AppState;

/// Create the admin router
pub fn router() -> Router<AppState> {
    Router::new()
        // Pages
        .route("/", get(dashboard))
        .route("/collections", get(collections_page))
        .route("/collections/:name", get(collection_detail))
        .route("/visualize", get(visualizer_page))
        .route("/visualize/:collection", get(visualizer_with_collection))
        .route("/tokens", get(tokens_page))
        // HTMX partials
        .route("/partials/documents/:collection", get(partial_documents))
        .route(
            "/partials/documents/:collection/:id",
            get(partial_document_detail),
        )
        .route("/partials/search/:collection", get(partial_search))
        // Collection management API
        .route("/api/collections", post(create_collection))
        .route("/api/collections/:name", delete(delete_collection))
        // Document management API
        .route("/api/collections/:name/documents", post(create_document))
        .route("/api/collections/:name/documents/:id", delete(delete_document))
        // Edge management API
        .route("/api/collections/:name/edges", post(create_edge))
        // Token management API
        .route("/api/tokens", get(list_tokens).post(create_token))
        .route("/api/tokens/:id", delete(revoke_token))
        // Visualizer data API
        .route("/api/visualizer/:collection", get(visualizer_data))
        .route("/api/visualizer/:collection/commit", post(visualizer_commit))
        .route("/api/visualizer/:collection/search", get(visualizer_search))
        .route("/api/visualizer/:collection/tree", get(visualizer_tree_traverse))
        .route("/api/visualizer/:collection/embed", post(visualizer_embed))
        // LLM Chat API
        .route("/api/chat/:collection", post(chat_stream))
        // Static files
        .nest_service("/static", ServeDir::new("static"))
}

// === Page Handlers ===

async fn dashboard(State(state): State<AppState>) -> impl IntoResponse {
    let db = state.db.lock().unwrap();
    let collection_names = db.list_collections().unwrap_or_default();

    let mut collections = Vec::new();
    let mut total_documents = 0;
    let mut temporal_count = 0;

    for info in collection_names {
        let doc_count = info.num_documents as usize;

        let has_temporal = db.has_temporal(&info.name).unwrap_or(false);
        let snapshot_count = if has_temporal {
            temporal_count += 1;
            db.list_snapshots(&info.name, None, 1000, 0)
                .map(|s| s.len())
                .unwrap_or(0)
        } else {
            0
        };

        total_documents += doc_count;

        collections.push(CollectionInfo {
            name: info.name,
            document_count: doc_count,
            has_temporal,
            snapshot_count,
        });
    }

    DashboardTemplate {
        base: BaseContext::default(),
        collections,
        total_documents,
        temporal_count,
    }
}

async fn collections_page(State(state): State<AppState>) -> impl IntoResponse {
    let db = state.db.lock().unwrap();
    let collection_names = db.list_collections().unwrap_or_default();

    let collections: Vec<CollectionInfo> = collection_names
        .into_iter()
        .map(|info| {
            let doc_count = info.num_documents as usize;
            let has_temporal = db.has_temporal(&info.name).unwrap_or(false);
            let snapshot_count = if has_temporal {
                db.list_snapshots(&info.name, None, 1000, 0)
                    .map(|s| s.len())
                    .unwrap_or(0)
            } else {
                0
            };

            CollectionInfo {
                name: info.name,
                document_count: doc_count,
                has_temporal,
                snapshot_count,
            }
        })
        .collect();

    CollectionsTemplate {
        base: BaseContext::default(),
        collections,
    }
}

#[derive(Deserialize)]
struct PaginationQuery {
    page: Option<usize>,
    per_page: Option<usize>,
}

async fn collection_detail(
    State(state): State<AppState>,
    Path(name): Path<String>,
    Query(query): Query<PaginationQuery>,
) -> Response {
    let db = state.db.lock().unwrap();

    let coll_info = match db.get_collection(&name) {
        Ok(c) => c,
        Err(_) => return Redirect::to("/admin/collections").into_response(),
    };

    let page = query.page.unwrap_or(1);
    let per_page = query.per_page.unwrap_or(50);
    let offset = (page - 1) * per_page;

    let total_count = coll_info.num_documents as usize;
    let total_pages = (total_count + per_page - 1) / per_page;

    let docs = db
        .list_documents(&name, per_page, offset)
        .unwrap_or_default();

    let documents: Vec<DocumentSummary> = docs
        .into_iter()
        .map(|doc| {
            let label = doc
                .data
                .get("name")
                .or_else(|| doc.data.get("label"))
                .or_else(|| doc.data.get("title"))
                .and_then(|v| v.as_str())
                .unwrap_or(&doc.id)
                .to_string();

            let doc_type = doc
                .data
                .get("type")
                .and_then(|v| v.as_str())
                .unwrap_or("unknown")
                .to_string();

            DocumentSummary {
                id: doc.id,
                label,
                doc_type,
            }
        })
        .collect();

    let has_temporal = db.has_temporal(&name).unwrap_or(false);
    let snapshot_count = if has_temporal {
        db.list_snapshots(&name, None, 1000, 0)
            .map(|s| s.len())
            .unwrap_or(0)
    } else {
        0
    };

    CollectionDetailTemplate {
        base: BaseContext::default(),
        collection: CollectionInfo {
            name,
            document_count: total_count,
            has_temporal,
            snapshot_count,
        },
        documents,
        page,
        total_pages,
    }
    .into_response()
}

async fn visualizer_page(State(state): State<AppState>) -> impl IntoResponse {
    // Get first available collection with temporal data
    let db = state.db.lock().unwrap();
    let collection = db
        .list_collections()
        .unwrap_or_default()
        .into_iter()
        .find(|c| db.has_temporal(&c.name).unwrap_or(false))
        .map(|c| c.name)
        .unwrap_or_default();

    VisualizerTemplate {
        collection,
        llm_enabled: state.llm.is_ready(),
    }
}

async fn visualizer_with_collection(
    State(state): State<AppState>,
    Path(collection): Path<String>,
) -> impl IntoResponse {
    VisualizerTemplate {
        collection,
        llm_enabled: state.llm.is_ready(),
    }
}

/// API endpoint that returns visualizer data as JSON
async fn visualizer_data(
    State(state): State<AppState>,
    Path(collection): Path<String>,
) -> Response {
    let db = state.db.lock().unwrap();

    // Check if collection exists and has temporal enabled
    if db.get_collection(&collection).is_err() {
        return Json(json!({ "error": "Collection not found" })).into_response();
    }

    if !db.has_temporal(&collection).unwrap_or(false) {
        return Json(json!({ "error": "Collection does not have temporal enabled" })).into_response();
    }

    // Edge field names to look for when building graph relationships
    // This should include all relationship types used in the visualizer
    let edge_fields = [
        // Standard relationship types
        "calls", "uses", "imports", "extends", "implements",
        "child_of", "belongs_to", "authored_by", "depends_on", "related_to",
        "references", "contains", "parent", "children", "classified_as",
        "located_in", "top_contributors", "depended_by",
        // Additional types from visualizer edge popup
        "owns", "has_domain",
    ];

    // Get all snapshots and sort by effective_at (for historical imports) or created_at
    let mut snapshots = db.list_snapshots(&collection, None, 1000, 0).unwrap_or_default();
    // Sort by effective_at if set, otherwise created_at (oldest first for proper timeline)
    snapshots.sort_by(|a, b| {
        let a_time = a.effective_at.unwrap_or(a.created_at);
        let b_time = b.effective_at.unwrap_or(b.created_at);
        a_time.cmp(&b_time)
    });

    let mut branes_data: Vec<serde_json::Value> = Vec::new();

    for (idx, snapshot) in snapshots.iter().enumerate() {
        // Get documents at this snapshot
        let docs = db.list_documents_at(&collection, &snapshot.id, 100000, 0)
            .unwrap_or_default();

        // Build node IDs set for edge filtering
        let node_ids: std::collections::HashSet<String> = docs.iter()
            .filter_map(|d| d.get("id").and_then(|v| v.as_str()).map(|s| s.to_string()))
            .collect();

        // Build edges from document fields
        // First check known edge fields, then dynamically detect any field with array of node IDs
        let mut edges: Vec<serde_json::Value> = Vec::new();
        for doc in &docs {
            let doc_id = doc.get("id").and_then(|v| v.as_str()).unwrap_or("");
            if let Some(obj) = doc.as_object() {
                // Check known edge fields first
                for field in &edge_fields {
                    if let Some(targets) = obj.get(*field) {
                        if let Some(arr) = targets.as_array() {
                            for target in arr {
                                if let Some(target_id) = target.as_str() {
                                    if node_ids.contains(target_id) {
                                        edges.push(json!({
                                            "source": doc_id,
                                            "target": target_id,
                                            "type": field
                                        }));
                                    }
                                }
                            }
                        }
                    }
                }

                // Also check any other fields that might be edge arrays (for custom edge types)
                for (field_name, field_value) in obj.iter() {
                    // Skip known non-edge fields
                    if field_name == "id" || field_name == "name" || field_name == "type"
                        || field_name == "code" || field_name == "description"
                        || edge_fields.contains(&field_name.as_str()) {
                        continue;
                    }
                    // Check if it's an array of strings that reference other nodes
                    if let Some(arr) = field_value.as_array() {
                        for target in arr {
                            if let Some(target_id) = target.as_str() {
                                if node_ids.contains(target_id) {
                                    edges.push(json!({
                                        "source": doc_id,
                                        "target": target_id,
                                        "type": field_name
                                    }));
                                }
                            }
                        }
                    }
                }
            }
        }

        // Get delta/string changes from previous snapshot
        let string_data = if idx > 0 {
            let prev_snapshot = &snapshots[idx - 1];
            match db.get_delta(&collection, &prev_snapshot.id, &snapshot.id) {
                Ok(delta) => {
                    use branedb_core::DeltaOperation;
                    let changes: Vec<serde_json::Value> = delta.changes.iter().map(|change| {
                        let operation = match &change.operation {
                            DeltaOperation::Created => "created",
                            DeltaOperation::Modified => "modified",
                            DeltaOperation::Deleted => "deleted",
                            DeltaOperation::Renamed => "modified",
                        };
                        json!({
                            "doc_id": change.doc_id,
                            "operation": operation,
                            "field_changes": change.field_changes,
                            "old_data": change.old_data,
                            "new_data": change.new_data
                        })
                    }).collect();
                    json!({ "changes": changes })
                }
                Err(_) => serde_json::Value::Null,
            }
        } else {
            serde_json::Value::Null
        };

        // Build report from snapshot report or metadata
        let report = match db.get_snapshot_report(&collection, &snapshot.id, "summary").ok().flatten() {
            Some(report) => json!({
                "content": report.content,
                "created_at": report.created_at,
                "report_type": report.report_type
            }),
            None => {
                // Fallback: build from metadata
                let meta = snapshot.metadata.as_ref();
                json!({
                    "content": {
                        "name": meta.and_then(|m| m.get("name")).and_then(|v| v.as_str()).unwrap_or(""),
                        "description": meta.and_then(|m| m.get("description")).and_then(|v| v.as_str()).unwrap_or("")
                    }
                })
            }
        };

        branes_data.push(json!({
            "id": snapshot.id,
            "branch": snapshot.branch,
            "created_at": snapshot.created_at,
            "effective_at": snapshot.effective_at,
            "parent_id": snapshot.parent_id,
            "metadata": snapshot.metadata,
            "report": report,
            "string": string_data,
            "index": idx,
            "docs": docs,
            "edges": edges
        }));
    }

    Json(branes_data).into_response()
}

/// Request body for visualizer commit
#[derive(Debug, Deserialize)]
struct VisualizerCommitRequest {
    message: Option<String>,
    added_nodes: Vec<serde_json::Value>,
    added_edges: Vec<VisualizerEdge>,
}

#[derive(Debug, Deserialize)]
struct VisualizerEdge {
    source: String,
    target: String,
    #[serde(rename = "type")]
    edge_type: String,
}

/// Commit changes from the visualizer (create new documents, edges, and snapshot)
async fn visualizer_commit(
    State(state): State<AppState>,
    Path(collection): Path<String>,
    Json(req): Json<VisualizerCommitRequest>,
) -> impl IntoResponse {
    use branedb_core::{CommitSnapshotOptions, Document};

    let db = state.db.lock().unwrap();

    // Check if collection has temporal enabled
    if !db.has_temporal(&collection).unwrap_or(false) {
        return Json(json!({
            "ok": false,
            "message": "Collection does not have temporal features enabled"
        }));
    }

    // Add new documents
    for node in &req.added_nodes {
        let id = node.get("id").and_then(|v| v.as_str()).unwrap_or("");
        if id.is_empty() {
            return Json(json!({
                "ok": false,
                "message": "Node missing 'id' field"
            }));
        }

        let doc = Document {
            id: id.to_string(),
            data: node.clone(),
        };

        if let Err(e) = db.upsert_document(&collection, doc) {
            return Json(json!({
                "ok": false,
                "message": format!("Failed to create node '{}': {}", id, e)
            }));
        }
    }

    // Add edges (update source documents to include edge relationships)
    for edge in &req.added_edges {
        // Get the source document
        let source_doc = match db.get_document(&collection, &edge.source) {
            Ok(doc) => doc,
            Err(e) => {
                return Json(json!({
                    "ok": false,
                    "message": format!("Source document '{}' not found: {}", edge.source, e)
                }));
            }
        };

        // Update the source document to add the edge
        let mut data = source_doc.data.clone();
        if let Some(obj) = data.as_object_mut() {
            let field = &edge.edge_type;
            let existing = obj.get(field).cloned();

            match existing {
                Some(serde_json::Value::Array(mut arr)) => {
                    let target_val = serde_json::Value::String(edge.target.clone());
                    if !arr.contains(&target_val) {
                        arr.push(target_val);
                        obj.insert(field.clone(), serde_json::Value::Array(arr));
                    }
                }
                Some(_) => {
                    return Json(json!({
                        "ok": false,
                        "message": format!("Field '{}' exists but is not an array", field)
                    }));
                }
                None => {
                    obj.insert(field.clone(), serde_json::json!([edge.target.clone()]));
                }
            }
        }

        let updated_doc = Document {
            id: edge.source.clone(),
            data,
        };

        if let Err(e) = db.upsert_document(&collection, updated_doc) {
            return Json(json!({
                "ok": false,
                "message": format!("Failed to add edge: {}", e)
            }));
        }
    }

    // Commit a new snapshot
    let options = CommitSnapshotOptions {
        name: req.message.clone(),
        description: req.message,
        metadata: None,
        effective_at: None,
    };

    match db.commit_snapshot(&collection, &options) {
        Ok(snapshot_id) => Json(json!({
            "ok": true,
            "snapshot_id": snapshot_id,
            "nodes_added": req.added_nodes.len(),
            "edges_added": req.added_edges.len()
        })),
        Err(e) => Json(json!({
            "ok": false,
            "message": format!("Failed to commit snapshot: {}", e)
        })),
    }
}

/// Search query for visualizer
#[derive(Debug, Deserialize)]
struct VisualizerSearchQuery {
    q: String,
    /// Optional filter to narrow results (e.g., "type:domain" or "type:[company,domain]")
    filter_by: Option<String>,
    /// Search mode: "fts" (default) or "semantic"
    #[serde(default)]
    mode: SearchMode,
    /// Minimum similarity score for semantic search (0.0 to 1.0, default 0.3)
    min_score: Option<f32>,
    /// Snapshot ID for point-in-time semantic search (None = current state)
    snapshot_id: Option<String>,
}

#[derive(Debug, Deserialize, Default, Clone, Copy, PartialEq)]
#[serde(rename_all = "lowercase")]
enum SearchMode {
    #[default]
    Fts,
    /// Semantic search at current/specified snapshot
    Semantic,
    /// Semantic search across ALL snapshots (full temporal)
    Temporal,
}

/// Search documents for the visualizer using FTS5 or semantic search
///
/// Returns matching document IDs so the visualizer can highlight them
async fn visualizer_search(
    State(state): State<AppState>,
    Path(collection): Path<String>,
    Query(query): Query<VisualizerSearchQuery>,
) -> Response {
    use branedb_core::SearchOptions;

    let mut db = state.db.lock().unwrap();

    // Check if collection exists
    if db.get_collection(&collection).is_err() {
        return Json(json!({ "error": "Collection not found" })).into_response();
    }

    // Semantic search mode (single snapshot)
    #[cfg(feature = "embeddings")]
    if query.mode == SearchMode::Semantic {
        return semantic_search_handler(&mut db, &collection, &query).into_response();
    }

    // Temporal semantic search mode (all snapshots)
    #[cfg(feature = "embeddings")]
    if query.mode == SearchMode::Temporal {
        return temporal_search_handler(&mut db, &collection, &query).into_response();
    }

    #[cfg(not(feature = "embeddings"))]
    if query.mode == SearchMode::Semantic || query.mode == SearchMode::Temporal {
        return Json(json!({
            "error": "Semantic search not available (embeddings feature not enabled)"
        }))
        .into_response();
    }

    // FTS search (default)
    let options = SearchOptions {
        limit: Some(1000), // Return up to 1000 matching IDs
        filter_by: query.filter_by.clone(),
        ..Default::default()
    };

    match db.search(&collection, &query.q, options) {
        Ok(result) => {
            // Get first appearance dates for all matched docs
            let doc_ids: Vec<String> = result.hits.iter().map(|h| h.id.clone()).collect();
            let first_dates = db
                .get_first_appearance_dates(&collection, &doc_ids)
                .unwrap_or_default();

            // Return IDs, docs, and first appearance timestamps
            let hits: Vec<serde_json::Value> = result
                .hits
                .into_iter()
                .map(|hit| {
                    let first_appearance = first_dates.get(&hit.id).copied();
                    json!({
                        "id": hit.id,
                        "score": hit.score,
                        "document": hit.document,
                        "first_appearance": first_appearance
                    })
                })
                .collect();

            Json(json!({
                "found": result.found,
                "hits": hits,
                "search_time_ms": result.search_time_ms,
                "mode": "fts"
            }))
            .into_response()
        }
        Err(e) => Json(json!({
            "error": format!("Search failed: {}", e)
        }))
        .into_response(),
    }
}

/// Handle semantic search requests
#[cfg(feature = "embeddings")]
fn semantic_search_handler(
    db: &mut branedb_core::Brane,
    collection: &str,
    query: &VisualizerSearchQuery,
) -> axum::response::Json<serde_json::Value> {
    use branedb_core::SemanticSearchOptions;
    use std::time::Instant;

    let start = Instant::now();

    let options = SemanticSearchOptions {
        limit: Some(100), // Semantic search is more expensive, limit results
        min_score: query.min_score.or(Some(0.3)), // Default 0.3 similarity threshold
        snapshot_id: query.snapshot_id.clone(),
        ..Default::default()
    };

    let search_result = if let Some(snapshot_id) = &query.snapshot_id {
        db.semantic_search_at(collection, &query.q, snapshot_id, &options)
    } else {
        db.semantic_search(collection, &query.q, &options)
    };

    match search_result {
        Ok(results) => {
            // Get first appearance dates for matched docs
            let doc_ids: Vec<String> = results.iter().map(|h| h.doc_id.clone()).collect();
            let first_dates = db
                .get_first_appearance_dates(collection, &doc_ids)
                .unwrap_or_default();

            let hits: Vec<serde_json::Value> = results
                .into_iter()
                .map(|hit| {
                    let first_appearance = first_dates.get(&hit.doc_id).copied();
                    json!({
                        "id": hit.doc_id,
                        "score": hit.score,
                        "document": hit.document,
                        "first_appearance": first_appearance
                    })
                })
                .collect();

            let search_time_ms = start.elapsed().as_millis() as u64;

            Json(json!({
                "found": hits.len(),
                "hits": hits,
                "search_time_ms": search_time_ms,
                "mode": "semantic"
            }))
        }
        Err(e) => Json(json!({
            "error": format!("Semantic search failed: {}", e),
            "hint": "Ensure documents are embedded. Use the embed endpoint first."
        })),
    }
}

/// Handle temporal semantic search requests (across all snapshots)
#[cfg(feature = "embeddings")]
fn temporal_search_handler(
    db: &mut branedb_core::Brane,
    collection: &str,
    query: &VisualizerSearchQuery,
) -> axum::response::Json<serde_json::Value> {
    use branedb_core::SemanticSearchOptions;
    use std::time::Instant;

    let start = Instant::now();

    let options = SemanticSearchOptions {
        limit: Some(100),
        min_score: query.min_score.or(Some(0.3)),
        ..Default::default()
    };

    match db.semantic_search_all(collection, &query.q, &options) {
        Ok(results) => {
            let hits: Vec<serde_json::Value> = results
                .into_iter()
                .map(|hit| {
                    json!({
                        "id": hit.doc_id,
                        "score": hit.score,
                        "document": hit.document,
                        "first_appearance": hit.first_timestamp,
                        "first_snapshot": hit.first_appearance,
                        "matching_snapshots": hit.matching_snapshots,
                        "snapshot_count": hit.matching_snapshots.len()
                    })
                })
                .collect();

            let search_time_ms = start.elapsed().as_millis() as u64;

            Json(json!({
                "found": hits.len(),
                "hits": hits,
                "search_time_ms": search_time_ms,
                "mode": "temporal"
            }))
        }
        Err(e) => Json(json!({
            "error": format!("Temporal search failed: {}", e),
            "hint": "Ensure documents are embedded across all snapshots."
        })),
    }
}

/// Request body for embedding documents
#[derive(Debug, Deserialize)]
struct EmbedRequest {
    /// Snapshot ID to embed documents for (ignored if all_snapshots is true)
    snapshot_id: Option<String>,
    /// Optional list of specific document IDs to embed (if empty, embeds all)
    doc_ids: Option<Vec<String>>,
    /// Field to use for embedding content (default: uses all string fields)
    content_field: Option<String>,
    /// If true, embed documents across all snapshots
    #[serde(default)]
    all_snapshots: bool,
}

/// Embed documents for semantic search
async fn visualizer_embed(
    State(state): State<AppState>,
    Path(collection): Path<String>,
    Json(request): Json<EmbedRequest>,
) -> Response {
    #[cfg(feature = "embeddings")]
    {
        let mut db = state.db.lock().unwrap();

        // Check if collection exists
        if db.get_collection(&collection).is_err() {
            return Json(json!({ "error": "Collection not found" })).into_response();
        }

        // Get list of snapshots to embed
        let snapshots_to_embed: Vec<String> = if request.all_snapshots {
            // Embed across all snapshots
            db.list_snapshots(&collection, None, 1000, 0)
                .unwrap_or_default()
                .into_iter()
                .map(|s| s.id)
                .collect()
        } else if let Some(ref snapshot_id) = request.snapshot_id {
            vec![snapshot_id.clone()]
        } else {
            return Json(json!({ "error": "Either snapshot_id or all_snapshots must be specified" })).into_response();
        };

        if snapshots_to_embed.is_empty() {
            return Json(json!({
                "ok": true,
                "embedded": 0,
                "skipped": 0,
                "snapshots": 0,
                "message": "No snapshots found"
            }))
            .into_response();
        }

        let mut total_embedded = 0;
        let mut total_docs = 0;
        let mut snapshots_processed = 0;

        for snapshot_id in &snapshots_to_embed {
            // Get documents at this snapshot
            let docs_to_embed: Vec<(String, String)> = match &request.doc_ids {
                Some(ids) => {
                    // Embed specific documents at this snapshot
                    ids.iter()
                        .filter_map(|id| {
                            db.get_document_at(&collection, id, snapshot_id)
                                .ok()
                                .flatten()
                                .map(|data| {
                                    let content = extract_content_for_embedding(&data, &request.content_field);
                                    (id.clone(), content)
                                })
                        })
                        .collect()
                }
                None => {
                    // Embed all documents at this snapshot
                    // list_documents_at returns Vec<serde_json::Value> with "id" field inside
                    db.list_documents_at(&collection, snapshot_id, 10000, 0)
                        .unwrap_or_default()
                        .into_iter()
                        .filter_map(|doc| {
                            let id = doc.get("id")?.as_str()?.to_string();
                            let content = extract_content_for_embedding(&doc, &request.content_field);
                            Some((id, content))
                        })
                        .collect()
                }
            };

            if docs_to_embed.is_empty() {
                continue;
            }

            total_docs += docs_to_embed.len();

            // Convert to the format expected by embed_documents_batch
            let docs_refs: Vec<(&str, &str)> = docs_to_embed
                .iter()
                .map(|(id, content)| (id.as_str(), content.as_str()))
                .collect();

            match db.embed_documents_batch(&collection, &docs_refs, snapshot_id) {
                Ok(count) => {
                    total_embedded += count;
                    snapshots_processed += 1;
                }
                Err(e) => {
                    return Json(json!({
                        "ok": false,
                        "error": format!("Embedding failed at snapshot {}: {}", snapshot_id, e),
                        "embedded_before_error": total_embedded
                    }))
                    .into_response();
                }
            }
        }

        let skipped = total_docs - total_embedded;
        Json(json!({
            "ok": true,
            "embedded": total_embedded,
            "skipped": skipped,
            "total": total_docs,
            "snapshots": snapshots_processed,
            "message": format!("Embedded {} documents across {} snapshots", total_embedded, snapshots_processed)
        }))
        .into_response()
    }

    #[cfg(not(feature = "embeddings"))]
    Json(json!({
        "ok": false,
        "error": "Embeddings feature not enabled"
    }))
    .into_response()
}

/// Extract content from document for embedding
#[cfg(feature = "embeddings")]
fn extract_content_for_embedding(data: &serde_json::Value, content_field: &Option<String>) -> String {
    use serde_json::Value;

    if let Some(field) = content_field {
        // Use specific field if provided
        if let Some(Value::String(s)) = data.get(field) {
            return s.clone();
        }
    }

    // Otherwise concatenate all string fields
    let mut parts = Vec::new();

    if let Value::Object(map) = data {
        // Prioritize certain fields
        for field in &["name", "title", "label", "description", "content", "text"] {
            if let Some(Value::String(s)) = map.get(*field) {
                parts.push(s.clone());
            }
        }

        // Add other string fields
        for (key, value) in map {
            if !["name", "title", "label", "description", "content", "text", "id", "type"].contains(&key.as_str()) {
                if let Value::String(s) = value {
                    parts.push(format!("{}: {}", key, s));
                }
            }
        }
    }

    parts.join(" | ")
}

/// Query parameters for tree traversal
#[derive(Debug, Deserialize)]
struct TreeTraverseQuery {
    /// Comma-separated list of seed node IDs
    seeds: String,
    /// Direction: "to_root", "to_leaves", or "both"
    #[serde(default = "default_direction")]
    direction: String,
    /// Field name containing parent reference
    #[serde(default = "default_parent_field")]
    parent_field: String,
    /// Maximum traversal depth
    max_depth: Option<usize>,
    /// Maximum nodes to return
    max_nodes: Option<usize>,
}

fn default_direction() -> String {
    "both".to_string()
}

fn default_parent_field() -> String {
    "parent".to_string()
}

/// Traverse a tree structure following parent field references
async fn visualizer_tree_traverse(
    State(state): State<AppState>,
    Path(collection): Path<String>,
    Query(query): Query<TreeTraverseQuery>,
) -> Response {
    use branedb_core::{TraverseDirection, TreeTraverseOptions};

    let db = state.db.lock().unwrap();

    // Check if collection exists
    if db.get_collection(&collection).is_err() {
        return Json(json!({ "error": "Collection not found" })).into_response();
    }

    // Parse seed IDs
    let seed_ids: Vec<String> = query
        .seeds
        .split(',')
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .collect();

    if seed_ids.is_empty() {
        return Json(json!({ "error": "No seed IDs provided" })).into_response();
    }

    // Parse direction
    let direction = match query.direction.as_str() {
        "to_root" => TraverseDirection::ToRoot,
        "to_leaves" => TraverseDirection::ToLeaves,
        _ => TraverseDirection::Both,
    };

    let options = TreeTraverseOptions {
        direction,
        parent_field: query.parent_field,
        max_depth: query.max_depth,
        max_nodes: query.max_nodes,
    };

    match db.tree_traverse(&collection, &seed_ids, options) {
        Ok(result) => {
            // Convert to JSON response
            let nodes: Vec<serde_json::Value> = result
                .nodes
                .into_iter()
                .map(|node| {
                    json!({
                        "id": node.id,
                        "type": node.node_type,
                        "document": node.document,
                        "_depth": node._depth,
                        "_is_hit": node._is_hit
                    })
                })
                .collect();

            let edges: Vec<serde_json::Value> = result
                .edges
                .into_iter()
                .map(|edge| {
                    json!({
                        "source": edge.source,
                        "target": edge.target,
                        "type": edge.edge_type
                    })
                })
                .collect();

            Json(json!({
                "nodes": nodes,
                "edges": edges,
                "root_path": result.root_path
            }))
            .into_response()
        }
        Err(e) => Json(json!({
            "error": format!("Tree traversal failed: {}", e)
        }))
        .into_response(),
    }
}

// === LLM Chat Handler ===

/// Chat with LLM, streaming responses via SSE
/// Tool calls trigger searches that the frontend can visualize
async fn chat_stream(
    State(state): State<AppState>,
    Path(collection): Path<String>,
    Json(request): Json<ChatRequest>,
) -> Response {
    use branedb_core::SearchOptions;

    // Check if LLM is enabled
    if !state.llm.is_ready() {
        return Json(json!({ "error": "LLM chat is not enabled" })).into_response();
    }

    // Get collection info for system prompt
    let (doc_count, snapshot_count, types) = {
        let db = state.db.lock().unwrap();

        // Check collection exists
        if db.get_collection(&collection).is_err() {
            return Json(json!({ "error": "Collection not found" })).into_response();
        }

        let doc_count = db
            .list_documents(&collection, 1, 0)
            .map(|_| {
                db.list_collections()
                    .unwrap_or_default()
                    .iter()
                    .find(|c| c.name == collection)
                    .map(|c| c.num_documents)
                    .unwrap_or(0)
            })
            .unwrap_or(0);

        let snapshot_count = db
            .list_snapshots(&collection, None, 1000, 0)
            .map(|s| s.len())
            .unwrap_or(0);

        // Get unique types from documents
        let docs = db.list_documents(&collection, 500, 0).unwrap_or_default();
        let mut types: Vec<String> = docs
            .iter()
            .filter_map(|d| {
                d.data
                    .get("type")
                    .and_then(|v| v.as_str())
                    .map(|s| s.to_string())
            })
            .collect();
        types.sort();
        types.dedup();

        (doc_count, snapshot_count, types)
    };

    // Build system prompt
    let system_prompt = format!(
        r#"You are a helpful assistant for exploring the "{}" collection in BraneDB, a temporal graph database.

## Collection info
- Document types: {}
- Documents: {}
- Snapshots: {} (temporal history)

## Tools
- search_documents: Full-text search. Returns results with `_registered_date` (first appearance date).
- get_document: Get full document by ID.
- expand_graph: Find documents connected to a node via relationships.

## Tips
- Search is full-text across all fields - broad queries find related documents
- Use expand_graph to traverse the graph from a starting node
- Each result includes `_registered_date` for temporal queries

The user sees a timeline of snapshots. Searches highlight matches across all snapshots showing data evolution.

Be concise."#,
        collection,
        if types.is_empty() {
            "unknown".to_string()
        } else {
            types.join(", ")
        },
        doc_count,
        snapshot_count
    );

    // Create Gemini client
    let client = GeminiClient::new(state.llm.api_key.clone(), state.llm.model.clone());

    // Clone what we need for the tool executor closure
    let db = state.db.clone();
    let coll = collection.clone();

    // Tool executor - executes tools and returns results
    let tool_executor = move |call: &ToolCall| -> Option<ToolResult> {
        let db = db.lock().unwrap();

        match call.name.as_str() {
            "search_documents" => {
                let query = call.args["query"].as_str().unwrap_or("");
                let type_filter = call.args.get("type_filter").and_then(|v| v.as_str());

                let options = SearchOptions {
                    limit: Some(50),
                    filter_by: type_filter.map(|t| format!("type:{}", t)),
                    ..Default::default()
                };

                match db.search(&coll, query, options) {
                    Ok(result) => {
                        // Collect doc IDs for first appearance lookup
                        let doc_ids: Vec<String> = result
                            .hits
                            .iter()
                            .take(50)
                            .map(|hit| hit.id.clone())
                            .collect();

                        // Get first appearance dates for all documents
                        let first_dates = db
                            .get_first_appearance_dates(&coll, &doc_ids)
                            .unwrap_or_default();

                        // Build time-bucketed results for easy LLM consumption
                        let mut entries: Vec<(String, String, String, String)> = Vec::new(); // (date, id, type, name)
                        let mut type_counts: std::collections::HashMap<String, usize> = std::collections::HashMap::new();

                        for hit in result.hits.iter().take(50) {
                            let date = first_dates.get(&hit.id)
                                .and_then(|&ts| chrono::DateTime::from_timestamp(ts, 0))
                                .map(|dt| dt.format("%Y-%m-%d").to_string())
                                .unwrap_or_else(|| "unknown".to_string());

                            let doc_type = hit.document.get("type")
                                .and_then(|v| v.as_str())
                                .unwrap_or("unknown")
                                .to_string();

                            let name = hit.document.get("name")
                                .and_then(|v| v.as_str())
                                .unwrap_or(&hit.id)
                                .to_string();

                            *type_counts.entry(doc_type.clone()).or_insert(0) += 1;
                            entries.push((date, hit.id.clone(), doc_type, name));
                        }

                        // Sort by date
                        entries.sort_by(|a, b| a.0.cmp(&b.0));

                        // Build formatted timeline
                        let mut timeline = String::new();
                        for (date, id, doc_type, name) in &entries {
                            let display = if name != id { format!("{} ({})", name, id) } else { id.clone() };
                            timeline.push_str(&format!("{}: {} [{}]\n", date, display, doc_type));
                        }

                        // Build type summary
                        let type_summary: Vec<String> = type_counts.iter()
                            .map(|(t, c)| format!("{}: {}", t, c))
                            .collect();

                        Some(ToolResult {
                            id: call.id.clone(),
                            name: call.name.clone(),
                            result: json!({
                                "found": result.found,
                                "showing": entries.len(),
                                "timeline": format!("Results by first appearance date:\n{}", timeline.trim()),
                                "types": type_summary.join(", "),
                            }),
                        })
                    }
                    Err(e) => Some(ToolResult {
                        id: call.id.clone(),
                        name: call.name.clone(),
                        result: json!({ "error": e.to_string() }),
                    }),
                }
            }
            "get_document" => {
                let id = call.args["id"].as_str().unwrap_or("");

                // Try exact ID first, then common prefixes
                let prefixes = ["", "domain:", "company:", "subdomain:", "nameserver:", "dns_record:", "toi:"];
                let mut found_doc = None;

                for prefix in prefixes {
                    let full_id = if prefix.is_empty() {
                        id.to_string()
                    } else {
                        format!("{}{}", prefix, id)
                    };

                    if let Ok(doc) = db.get_document(&coll, &full_id) {
                        found_doc = Some(doc);
                        break;
                    }
                }

                match found_doc {
                    Some(doc) => Some(ToolResult {
                        id: call.id.clone(),
                        name: call.name.clone(),
                        result: json!({
                            "id": doc.id,
                            "data": doc.data
                        }),
                    }),
                    None => {
                        // If not found, suggest using search instead
                        Some(ToolResult {
                            id: call.id.clone(),
                            name: call.name.clone(),
                            result: json!({
                                "error": format!("Document '{}' not found. Try using search_documents instead to find it.", id)
                            }),
                        })
                    }
                }
            }
            "expand_graph" => {
                let seeds: Vec<String> = call.args["seeds"]
                    .as_array()
                    .map(|arr| {
                        arr.iter()
                            .filter_map(|v| v.as_str().map(|s| s.to_string()))
                            .collect()
                    })
                    .unwrap_or_default();
                let depth = call.args.get("depth").and_then(|v| v.as_u64()).unwrap_or(1) as usize;

                use branedb_core::ExpandOptions;
                let options = ExpandOptions {
                    depth,
                    max_nodes: Some(100),
                    ..Default::default()
                };

                match db.expand(&coll, &seeds, options) {
                    Ok(result) => {
                        let nodes: Vec<serde_json::Value> = result
                            .nodes
                            .into_iter()
                            .map(|n| {
                                json!({
                                    "id": n.id,
                                    "type": n.node_type,
                                })
                            })
                            .collect();

                        Some(ToolResult {
                            id: call.id.clone(),
                            name: call.name.clone(),
                            result: json!({
                                "nodes": nodes,
                                "edges_count": result.edges.len()
                            }),
                        })
                    }
                    Err(e) => Some(ToolResult {
                        id: call.id.clone(),
                        name: call.name.clone(),
                        result: json!({ "error": e.to_string() }),
                    }),
                }
            }
            _ => None,
        }
    };

    // Run the chat and collect events
    let events = match client
        .chat(&request.messages, Some(&system_prompt), tool_executor)
        .await
    {
        Ok(events) => events,
        Err(e) => {
            return Json(json!({ "error": e })).into_response();
        }
    };

    // Convert events to SSE stream
    let stream = futures::stream::iter(events.into_iter().map(|event| {
        let data = serde_json::to_string(&event).unwrap_or_default();
        Ok::<_, Infallible>(Event::default().data(data))
    }));

    Sse::new(stream).into_response()
}

async fn tokens_page(State(state): State<AppState>) -> impl IntoResponse {
    let tokens: Vec<TokenDisplay> = state
        .auth
        .token_manager
        .list()
        .into_iter()
        .map(token_to_display)
        .collect();

    TokensTemplate {
        base: BaseContext::default(),
        tokens,
    }
}

// === HTMX Partial Handlers ===

async fn partial_documents(
    State(state): State<AppState>,
    Path(collection): Path<String>,
    Query(query): Query<PaginationQuery>,
) -> Response {
    let db = state.db.lock().unwrap();

    // Verify collection exists
    if db.get_collection(&collection).is_err() {
        return Html("<div class=\"text-red-400\">Collection not found</div>".to_string()).into_response();
    }

    let per_page = query.per_page.unwrap_or(50);
    let offset = (query.page.unwrap_or(1) - 1) * per_page;

    let docs = db.list_documents(&collection, per_page, offset).unwrap_or_default();

    let documents: Vec<DocumentSummary> = docs
        .into_iter()
        .map(|doc| {
            let label = doc
                .data
                .get("name")
                .or_else(|| doc.data.get("label"))
                .and_then(|v| v.as_str())
                .unwrap_or(&doc.id)
                .to_string();

            let doc_type = doc
                .data
                .get("type")
                .and_then(|v| v.as_str())
                .unwrap_or("unknown")
                .to_string();

            DocumentSummary {
                id: doc.id,
                label,
                doc_type,
            }
        })
        .collect();

    DocumentListPartial {
        documents,
        collection,
    }.into_response()
}

async fn partial_document_detail(
    State(state): State<AppState>,
    Path((collection, id)): Path<(String, String)>,
) -> impl IntoResponse {
    let db = state.db.lock().unwrap();

    let doc = match db.get_document(&collection, &id) {
        Ok(d) => d,
        Err(_) => return Html("<div class=\"text-red-400\">Document not found</div>".to_string()),
    };

    let doc_type = doc
        .data
        .get("type")
        .and_then(|v| v.as_str())
        .unwrap_or("unknown")
        .to_string();

    let json = serde_json::to_string_pretty(&doc.data).unwrap_or_default();

    DocumentDetailPartial {
        id,
        doc_type,
        json,
        collection,
    }
    .to_string()
    .into()
}

#[derive(Deserialize)]
struct SearchQuery {
    q: String,
}

async fn partial_search(
    State(state): State<AppState>,
    Path(collection): Path<String>,
    Query(query): Query<SearchQuery>,
) -> Response {
    let db = state.db.lock().unwrap();

    let options = branedb_core::SearchOptions {
        limit: Some(50),
        ..Default::default()
    };

    let result = match db.search(&collection, &query.q, options) {
        Ok(r) => r,
        Err(_) => {
            return Html("<div class=\"text-red-400\">Search failed</div>".to_string()).into_response();
        }
    };

    let documents: Vec<DocumentSummary> = result
        .hits
        .into_iter()
        .map(|hit| {
            let label = hit
                .document
                .get("name")
                .or_else(|| hit.document.get("label"))
                .and_then(|v| v.as_str())
                .unwrap_or(&hit.id)
                .to_string();

            let doc_type = hit
                .document
                .get("type")
                .and_then(|v| v.as_str())
                .unwrap_or("unknown")
                .to_string();

            DocumentSummary {
                id: hit.id,
                label,
                doc_type,
            }
        })
        .collect();

    SearchResultsPartial {
        documents,
        collection,
        query: query.q,
        found: result.found,
    }.into_response()
}

// === Token Management API ===

async fn list_tokens(State(state): State<AppState>) -> impl IntoResponse {
    let tokens: Vec<TokenDisplay> = state
        .auth
        .token_manager
        .list()
        .into_iter()
        .map(token_to_display)
        .collect();

    Json(json!({ "tokens": tokens }))
}

#[derive(Deserialize)]
struct CreateTokenRequest {
    description: String,
    collections: Option<Vec<String>>,
    operations: Option<Vec<String>>,
    filter_by: Option<String>,
    expires_in_days: Option<i64>,
}

async fn create_token(
    State(state): State<AppState>,
    Json(req): Json<CreateTokenRequest>,
) -> impl IntoResponse {
    let operations: Vec<Operation> = req
        .operations
        .map(|ops| {
            ops.into_iter()
                .filter_map(|op| match op.as_str() {
                    "search" => Some(Operation::Search),
                    "read" => Some(Operation::Read),
                    "graph_expand" => Some(Operation::GraphExpand),
                    "graph_traverse" => Some(Operation::GraphTraverse),
                    "list_documents" => Some(Operation::ListDocuments),
                    "get_facets" => Some(Operation::GetFacets),
                    _ => None,
                })
                .collect()
        })
        .unwrap_or_else(|| {
            vec![
                Operation::Search,
                Operation::Read,
                Operation::GraphExpand,
                Operation::GraphTraverse,
                Operation::ListDocuments,
                Operation::GetFacets,
            ]
        });

    let expires_at = req
        .expires_in_days
        .map(|days| Utc::now() + chrono::Duration::days(days));

    let scope = TokenScope {
        collections: req.collections,
        operations,
        filter_by: req.filter_by,
        max_results: None,
    };

    let result = state
        .auth
        .token_manager
        .create_token(req.description, scope, expires_at);

    Json(json!({
        "ok": true,
        "token": token_to_display(result.token),
        "secret": result.secret
    }))
}

async fn revoke_token(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> impl IntoResponse {
    let revoked = state.auth.token_manager.revoke(&id);

    if revoked {
        Json(json!({ "ok": true }))
    } else {
        Json(json!({ "ok": false, "message": "Token not found" }))
    }
}

// === Collection Management API ===

#[derive(Deserialize)]
struct CreateCollectionRequest {
    name: String,
    fields: Vec<FieldDefRequest>,
    default_sorting_field: Option<String>,
}

#[derive(Deserialize)]
struct FieldDefRequest {
    name: String,
    #[serde(rename = "type")]
    field_type: String,
    #[serde(default)]
    optional: bool,
    #[serde(default)]
    facet: bool,
    #[serde(default)]
    sort: bool,
}

async fn create_collection(
    State(state): State<AppState>,
    Json(req): Json<CreateCollectionRequest>,
) -> impl IntoResponse {
    use branedb_core::{CollectionSchema, FieldDef};

    let schema = CollectionSchema {
        name: req.name.clone(),
        fields: req.fields.into_iter().map(|f| FieldDef {
            name: f.name,
            field_type: f.field_type,
            optional: f.optional,
            facet: f.facet,
            sort: f.sort,
        }).collect(),
        default_sorting_field: req.default_sorting_field,
    };

    let db = state.db.lock().unwrap();
    match db.create_collection(schema) {
        Ok(_) => Json(json!({ "ok": true, "name": req.name })),
        Err(e) => Json(json!({ "ok": false, "message": e.to_string() })),
    }
}

async fn delete_collection(
    State(state): State<AppState>,
    Path(name): Path<String>,
) -> impl IntoResponse {
    let db = state.db.lock().unwrap();
    match db.delete_collection(&name) {
        Ok(_) => Json(json!({ "ok": true })),
        Err(e) => Json(json!({ "ok": false, "message": e.to_string() })),
    }
}

// === Document Management API ===

#[derive(Deserialize)]
struct CreateDocumentRequest {
    id: String,
    #[serde(flatten)]
    data: serde_json::Value,
}

async fn create_document(
    State(state): State<AppState>,
    Path(collection): Path<String>,
    Json(req): Json<CreateDocumentRequest>,
) -> impl IntoResponse {
    use branedb_core::Document;

    let doc = Document {
        id: req.id.clone(),
        data: req.data,
    };

    let db = state.db.lock().unwrap();
    match db.upsert_document(&collection, doc) {
        Ok(_) => Json(json!({ "ok": true, "id": req.id })),
        Err(e) => Json(json!({ "ok": false, "message": e.to_string() })),
    }
}

async fn delete_document(
    State(state): State<AppState>,
    Path((collection, id)): Path<(String, String)>,
) -> impl IntoResponse {
    let db = state.db.lock().unwrap();
    match db.delete_document(&collection, &id) {
        Ok(_) => Json(json!({ "ok": true })),
        Err(e) => Json(json!({ "ok": false, "message": e.to_string() })),
    }
}

// === Edge Management API ===

#[derive(Deserialize)]
struct CreateEdgeRequest {
    source_id: String,
    target_id: String,
    relationship: String,
}

async fn create_edge(
    State(state): State<AppState>,
    Path(collection): Path<String>,
    Json(req): Json<CreateEdgeRequest>,
) -> impl IntoResponse {
    use branedb_core::Document;

    let db = state.db.lock().unwrap();

    // Get the source document
    let source_doc = match db.get_document(&collection, &req.source_id) {
        Ok(doc) => doc,
        Err(e) => return Json(json!({ "ok": false, "message": format!("Source document not found: {}", e) })),
    };

    // Verify target document exists
    if db.get_document(&collection, &req.target_id).is_err() {
        return Json(json!({ "ok": false, "message": "Target document not found" }));
    }

    // Update the source document to add the edge
    let mut data = source_doc.data.clone();
    if let Some(obj) = data.as_object_mut() {
        let field = &req.relationship;
        let existing = obj.get(field).cloned();

        match existing {
            Some(serde_json::Value::Array(mut arr)) => {
                // Add to existing array if not already present
                let target_val = serde_json::Value::String(req.target_id.clone());
                if !arr.contains(&target_val) {
                    arr.push(target_val);
                    obj.insert(field.clone(), serde_json::Value::Array(arr));
                }
            }
            Some(_) => {
                return Json(json!({ "ok": false, "message": format!("Field '{}' exists but is not an array", field) }));
            }
            None => {
                // Create new array with the target
                obj.insert(field.clone(), serde_json::json!([req.target_id.clone()]));
            }
        }
    }

    let updated_doc = Document {
        id: req.source_id.clone(),
        data,
    };

    match db.upsert_document(&collection, updated_doc) {
        Ok(_) => Json(json!({
            "ok": true,
            "source": req.source_id,
            "target": req.target_id,
            "relationship": req.relationship
        })),
        Err(e) => Json(json!({ "ok": false, "message": e.to_string() })),
    }
}

// === Helpers ===

fn token_to_display(token: ScopedToken) -> TokenDisplay {
    TokenDisplay {
        id: token.id,
        prefix: token.prefix,
        description: token.description,
        collections: token
            .scope
            .collections
            .map(|c| c.join(", "))
            .unwrap_or_else(|| "All".to_string()),
        operations: token
            .scope
            .operations
            .iter()
            .map(|o| format!("{:?}", o).to_lowercase())
            .collect::<Vec<_>>()
            .join(", "),
        expires_at: token.expires_at.map(|d| d.format("%Y-%m-%d").to_string()),
        created_at: token.created_at.format("%Y-%m-%d %H:%M").to_string(),
        last_used_at: token.last_used_at.map(|d| d.format("%Y-%m-%d %H:%M").to_string()),
    }
}
