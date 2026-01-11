//! Admin UI routes

use axum::{
    extract::{Path, Query, State},
    response::{
        sse::{Event, Sse},
        Html, IntoResponse, Redirect, Response,
    },
    routing::{delete, get, post, put},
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
use crate::embeddings::{EmbeddingConfig, EmbeddingProvider, EmbeddingService};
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
        // Schema management API
        .route("/api/collections/:name/schema", get(get_collection_schema).put(update_collection_schema))
        .route("/api/collections/:name/validate", post(validate_document))
        .route("/api/collections/:name/types", get(get_type_stats))
        .route("/api/collections/:name/analyze-types", post(analyze_types))
        .route("/api/collections/:name/reindex", post(reindex_collection))
        // Document management API
        .route("/api/collections/:name/documents", post(create_document))
        .route("/api/collections/:name/documents/:id", delete(delete_document))
        // Edge management API
        .route("/api/collections/:name/edges", post(create_edge))
        // Token management API
        .route("/api/tokens", get(list_tokens).post(create_token))
        .route("/api/tokens/:id", delete(revoke_token))
        // Usage API
        .route("/api/usage", get(get_usage))
        .route("/api/usage/sync", post(sync_usage))
        // Visualizer data API
        .route("/api/visualizer/:collection", get(visualizer_data))
        .route("/api/visualizer/:collection/commit", post(visualizer_commit))
        .route("/api/visualizer/:collection/search", get(visualizer_search))
        .route("/api/visualizer/:collection/semantic-search", post(visualizer_semantic_search))
        .route("/api/visualizer/:collection/semantic-search-text", post(visualizer_semantic_search_text))
        .route("/api/visualizer/:collection/tree", get(visualizer_tree_traverse))
        // LLM Chat API
        .route("/api/chat/:collection", post(chat_stream))
        // Static files
        .nest_service("/static", ServeDir::new("static"))
}

// === Page Handlers ===

async fn dashboard(State(state): State<AppState>) -> impl IntoResponse {
    let db = state.db.lock();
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
    let db = state.db.lock();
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
    let db = state.db.lock();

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
    let db = state.db.lock();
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
    let db = state.db.lock();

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
    let total_snapshots = snapshots.len();

    // Get the actual HEAD snapshot ID for fallback logic
    let head_snapshot_id = db.get_head_snapshot(&collection)
        .ok()
        .map(|s| s.id);

    for (idx, snapshot) in snapshots.iter().enumerate() {
        // Get documents at this snapshot
        let mut docs = db.list_documents_at(&collection, &snapshot.id, 100000, 0)
            .unwrap_or_default();

        // Fallback to live documents if:
        // 1. This snapshot has no documents AND
        // 2. It's either the last in display order OR the actual HEAD snapshot
        let is_last = idx == total_snapshots - 1;
        let is_head = head_snapshot_id.as_ref() == Some(&snapshot.id);
        if docs.is_empty() && (is_last || is_head) {
            // Query live documents directly as fallback
            if let Ok(live_docs) = db.list_documents(&collection, 100000, 0) {
                docs = live_docs.into_iter().map(|d| {
                    // Inject the id into the data object
                    let mut data = d.data;
                    if let serde_json::Value::Object(ref mut obj) = data {
                        obj.insert("id".to_string(), serde_json::Value::String(d.id));
                    }
                    data
                }).collect();
            }
        }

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
        let (string_data, diff_explanation) = if idx > 0 {
            let prev_snapshot = &snapshots[idx - 1];
            let delta_result = match db.get_delta(&collection, &prev_snapshot.id, &snapshot.id) {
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
            };

            // Get LLM diff explanation if available
            let explanation = db.get_delta_report(&collection, &prev_snapshot.id, &snapshot.id, "diff_explanation")
                .ok()
                .flatten()
                .map(|report| report.content);

            (delta_result, explanation)
        } else {
            (serde_json::Value::Null, None)
        };

        // Get entity change explanations if available
        let entity_explanations = db.get_snapshot_report(&collection, &snapshot.id, "entity_changes")
            .ok()
            .flatten()
            .map(|report| report.content);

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
            "diff_explanation": diff_explanation,
            "entity_explanations": entity_explanations,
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

    let db = state.db.lock();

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
}

/// Search documents for the visualizer using FTS5
///
/// Returns matching document IDs so the visualizer can highlight them
async fn visualizer_search(
    State(state): State<AppState>,
    Path(collection): Path<String>,
    Query(query): Query<VisualizerSearchQuery>,
) -> Response {
    use branedb_core::SearchOptions;
    use std::collections::HashSet;

    let db = state.db.lock();

    // Check if collection exists
    if db.get_collection(&collection).is_err() {
        return Json(json!({ "error": "Collection not found" })).into_response();
    }

    let start = std::time::Instant::now();

    // Check if searchable fields are explicitly configured
    let searchable_fields = db.get_searchable_fields(&collection);
    let has_searchable_schema = !searchable_fields.is_empty();

    // Track IDs we've already added to avoid duplicates
    let mut seen_ids: HashSet<String> = HashSet::new();
    let mut all_hits: Vec<serde_json::Value> = Vec::new();

    // Check if query looks like a document ID (starts with known prefixes)
    let query_looks_like_id = query.q.contains(':') && (
        query.q.starts_with("file:") ||
        query.q.starts_with("commit:") ||
        query.q.starts_with("author:") ||
        query.q.starts_with("branch:") ||
        query.q.starts_with("tag:") ||
        query.q.starts_with("issue:") ||
        query.q.starts_with("pr:") ||
        // Generic pattern: lowercase_word:something
        query.q.chars().take_while(|c| *c != ':').all(|c| c.is_ascii_lowercase() || c == '_')
    );

    // Search by document ID if: no searchable schema, OR query looks like a document ID
    if !has_searchable_schema || query_looks_like_id {
        let mut id_matches = db.search_documents_by_id(&collection, &query.q, 500)
            .unwrap_or_default();

        // If query looks like "prefix:filename" but no matches, also try just the filename part
        // e.g., "file:url.js" should also search for "url.js" to match "file:lib/url.js"
        if id_matches.is_empty() && query.q.contains(':') {
            if let Some(suffix) = query.q.split(':').last() {
                if !suffix.is_empty() {
                    id_matches = db.search_documents_by_id(&collection, suffix, 500)
                        .unwrap_or_default();
                }
            }
        }

        // Add ID matches first (they're more relevant when searching by name)
        for doc in &id_matches {
            // Apply type filter if specified
            if let Some(ref filter_str) = query.filter_by {
                if filter_str.starts_with("type:") {
                    let filter_type = &filter_str[5..];
                    let doc_type = doc.data.get("type")
                        .and_then(|v| v.as_str())
                        .unwrap_or_else(|| doc.id.split(':').next().unwrap_or(""));
                    if doc_type != filter_type {
                        continue;
                    }
                }
            }

            seen_ids.insert(doc.id.clone());
            all_hits.push(json!({
                "id": doc.id,
                "score": 100.0, // High score for ID matches
                "document": doc.data,
                "first_appearance": null
            }));
        }
    }

    // 2. Search using FTS5 for content matches
    let options = SearchOptions {
        limit: Some(1000),
        filter_by: query.filter_by.clone(),
        ..Default::default()
    };

    if let Ok(result) = db.search(&collection, &query.q, options) {
        // Add FTS matches that weren't already found by ID search
        for hit in result.hits {
            if !seen_ids.contains(&hit.id) {
                seen_ids.insert(hit.id.clone());
                all_hits.push(json!({
                    "id": hit.id,
                    "score": hit.score,
                    "document": hit.document,
                    "first_appearance": null
                }));
            }
        }
    }

    // Get first appearance dates for all matched docs
    let doc_ids: Vec<String> = all_hits.iter()
        .filter_map(|h| h.get("id").and_then(|v| v.as_str()).map(String::from))
        .collect();
    let first_dates = db
        .get_first_appearance_dates(&collection, &doc_ids)
        .unwrap_or_default();

    // Update first appearance in hits
    for hit in &mut all_hits {
        if let Some(id) = hit.get("id").and_then(|v| v.as_str()) {
            if let Some(&ts) = first_dates.get(id) {
                hit.as_object_mut().unwrap().insert(
                    "first_appearance".to_string(),
                    json!(ts)
                );
            }
        }
    }

    let search_time_ms = start.elapsed().as_millis() as u64;

    Json(json!({
        "found": all_hits.len(),
        "hits": all_hits,
        "search_time_ms": search_time_ms
    }))
    .into_response()
}

/// Request body for semantic search
#[derive(Debug, Deserialize)]
struct SemanticSearchRequest {
    /// The embedding vector to search for
    embedding: Vec<f32>,
    /// Number of results to return (default 20)
    k: Option<usize>,
    /// Optional filter to narrow results (e.g., "type:domain")
    filter_by: Option<String>,
}

/// Semantic search using embeddings for the visualizer
///
/// Returns nearest neighbors based on cosine similarity
async fn visualizer_semantic_search(
    State(state): State<AppState>,
    Path(collection): Path<String>,
    Json(req): Json<SemanticSearchRequest>,
) -> Response {
    use branedb_core::{EmbeddingIndex, HnswConfig};

    let db = state.db.lock();

    // Check if collection exists
    if db.get_collection(&collection).is_err() {
        return Json(json!({ "error": "Collection not found" })).into_response();
    }

    // Get all embeddings for the collection
    let embeddings = match db.get_all_embeddings(&collection) {
        Ok(embs) => embs,
        Err(e) => {
            return Json(json!({
                "error": format!("Failed to get embeddings: {}", e),
                "hint": "No embeddings stored for this collection. Use store_embedding to add vectors."
            })).into_response();
        }
    };

    if embeddings.is_empty() {
        return Json(json!({
            "error": "No embeddings found for this collection",
            "hint": "Use the embedding API to store vectors for documents before searching."
        })).into_response();
    }

    // Build HNSW index from embeddings
    let index = match EmbeddingIndex::build_from_embeddings(&collection, &embeddings, HnswConfig::default()) {
        Ok(idx) => idx,
        Err(e) => {
            return Json(json!({ "error": format!("Failed to build index: {}", e) })).into_response();
        }
    };

    // Check dimension match
    let stored_dims = index.dimensions();
    let query_dims = req.embedding.len();
    if query_dims != stored_dims {
        return Json(json!({
            "error": format!("Dimension mismatch: query has {} dimensions but stored embeddings have {}", query_dims, stored_dims),
            "hint": "Ensure query embeddings use the same model as stored embeddings."
        })).into_response();
    }

    // Search for nearest neighbors
    let k = req.k.unwrap_or(20);
    let results = index.search(&req.embedding, k, None);

    // Get first appearance dates for matched docs
    let doc_ids: Vec<String> = results.iter().map(|(id, _)| id.clone()).collect();
    let first_dates = db
        .get_first_appearance_dates(&collection, &doc_ids)
        .unwrap_or_default();

    // Build response with document data
    let mut hits: Vec<serde_json::Value> = Vec::new();
    for (entity_id, similarity) in results {
        // Apply filter if specified
        if let Some(ref filter) = req.filter_by {
            if let Ok(doc) = db.get_document(&collection, &entity_id) {
                // Simple filter parsing: "type:value" or "type:[val1,val2]"
                if let Some(filter_val) = filter.strip_prefix("type:") {
                    let doc_type = doc.data.get("type").and_then(|v| v.as_str()).unwrap_or("");
                    if filter_val.starts_with('[') && filter_val.ends_with(']') {
                        // Array filter: type:[a,b,c]
                        let types: Vec<&str> = filter_val[1..filter_val.len()-1].split(',').collect();
                        if !types.iter().any(|t| t.trim() == doc_type) {
                            continue;
                        }
                    } else if doc_type != filter_val {
                        continue;
                    }
                }
            }
        }

        let first_appearance = first_dates.get(&entity_id).copied();
        let document = db.get_document(&collection, &entity_id).ok().map(|d| d.data);

        hits.push(json!({
            "id": entity_id,
            "score": similarity,
            "document": document,
            "first_appearance": first_appearance
        }));
    }

    Json(json!({
        "found": hits.len(),
        "hits": hits,
        "embedding_count": embeddings.len()
    })).into_response()
}

/// Request body for text-based semantic search (generates embedding server-side)
#[derive(Debug, Deserialize)]
struct SemanticSearchTextRequest {
    /// The text query to search for
    query: String,
    /// Number of results to return (default 20)
    k: Option<usize>,
    /// Optional filter to narrow results (e.g., "type:domain")
    filter_by: Option<String>,
}

/// Semantic search using text query - generates embedding server-side using OpenAI
///
/// Requires OPENAI_API_KEY environment variable to be set
async fn visualizer_semantic_search_text(
    State(state): State<AppState>,
    Path(collection): Path<String>,
    Json(req): Json<SemanticSearchTextRequest>,
) -> Response {
    use branedb_core::{EmbeddingIndex, HnswConfig};

    // Get embeddings inside a block to ensure MutexGuard is dropped before await
    let embeddings_result: Result<(Vec<(String, Vec<f32>)>, usize), Response> = {
        let db = state.db.lock();

        // Check if collection exists
        if db.get_collection(&collection).is_err() {
            Err(Json(json!({ "error": "Collection not found" })).into_response())
        } else {
            // Get all embeddings for the collection
            match db.get_all_embeddings(&collection) {
                Ok(embs) if embs.is_empty() => {
                    Err(Json(json!({
                        "error": "No embeddings found for this collection",
                        "hint": "Use the embedding API to store vectors for documents before searching."
                    })).into_response())
                }
                Ok(embs) => {
                    let dims = embs[0].1.len();
                    Ok((embs, dims))
                }
                Err(e) => {
                    Err(Json(json!({
                        "error": format!("Failed to get embeddings: {}", e),
                        "hint": "No embeddings stored for this collection."
                    })).into_response())
                }
            }
        }
    }; // MutexGuard dropped here before await

    let (embeddings, stored_dims) = match embeddings_result {
        Ok(data) => data,
        Err(response) => return response,
    };

    // Use shared embedding service or create one for this request
    let embedding_service = match &state.embeddings {
        Some(svc) => svc.clone(),
        None => {
            // Try to create one from env (for backward compatibility)
            match EmbeddingService::from_env() {
                Ok(svc) => svc,
                Err(_) => {
                    return Json(json!({
                        "error": "Embedding service not configured",
                        "hint": "Set OPENAI_API_KEY to enable server-side embedding generation for semantic search."
                    })).into_response();
                }
            }
        }
    };

    // Configure for expected dimensions
    let config = EmbeddingConfig::new(
        EmbeddingProvider::OpenAI,
        embedding_service.model().to_string(),
        std::env::var("OPENAI_API_KEY").unwrap_or_default(),
    ).with_dimensions(stored_dims);
    let service = EmbeddingService::new(config);

    // Generate embedding for query text
    let query_embedding = match service.embed(&req.query).await {
        Ok(result) => result.embedding,
        Err(e) => {
            return Json(json!({
                "error": format!("Failed to generate embedding: {}", e),
                "hint": "Check your OPENAI_API_KEY and network connection."
            })).into_response();
        }
    };

    // Re-acquire lock for search
    let db = state.db.lock();

    // Build HNSW index from embeddings
    let index = match EmbeddingIndex::build_from_embeddings(&collection, &embeddings, HnswConfig::default()) {
        Ok(idx) => idx,
        Err(e) => {
            return Json(json!({ "error": format!("Failed to build index: {}", e) })).into_response();
        }
    };

    // Search for nearest neighbors
    let k = req.k.unwrap_or(20);
    let results = index.search(&query_embedding, k, None);

    // Get first appearance dates for matched docs
    let doc_ids: Vec<String> = results.iter().map(|(id, _)| id.clone()).collect();
    let first_dates = db
        .get_first_appearance_dates(&collection, &doc_ids)
        .unwrap_or_default();

    // Build response with document data
    let mut hits: Vec<serde_json::Value> = Vec::new();
    for (entity_id, similarity) in results {
        // Apply filter if specified
        if let Some(ref filter) = req.filter_by {
            if let Ok(doc) = db.get_document(&collection, &entity_id) {
                if let Some(filter_val) = filter.strip_prefix("type:") {
                    let doc_type = doc.data.get("type").and_then(|v| v.as_str()).unwrap_or("");
                    if filter_val.starts_with('[') && filter_val.ends_with(']') {
                        let types: Vec<&str> = filter_val[1..filter_val.len()-1].split(',').collect();
                        if !types.iter().any(|t| t.trim() == doc_type) {
                            continue;
                        }
                    } else if doc_type != filter_val {
                        continue;
                    }
                }
            }
        }

        let first_appearance = first_dates.get(&entity_id).copied();
        let document = db.get_document(&collection, &entity_id).ok().map(|d| d.data);

        hits.push(json!({
            "id": entity_id,
            "score": similarity,
            "document": document,
            "first_appearance": first_appearance
        }));
    }

    Json(json!({
        "found": hits.len(),
        "hits": hits,
        "embedding_count": embeddings.len(),
        "query": req.query
    })).into_response()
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

    let db = state.db.lock();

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
        let db = state.db.lock();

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
- search_documents: Full-text search. Returns timeline with type-specific summaries (commit messages, file paths, etc.)
- get_document: Get full document by ID (use for single document)
- get_documents: Get multiple documents by ID in one call (use for batch fetching, max 20)
- expand_graph: Find documents connected to a node via relationships
- get_document_history: Get ALL versions of a document across snapshots - shows evolution over time
- compare_snapshots: Compare a document between two snapshots - shows exactly what changed

## Workflow
1. START with search_documents to find relevant documents
2. Search results include summaries - for commits you'll see the message, for files the path, etc.
3. For MORE DETAIL about specific documents, use get_documents to fetch them
4. For TEMPORAL questions ("how did X evolve?"), use get_document_history
5. To see SPECIFIC CHANGES between two points, use compare_snapshots
6. Use expand_graph to explore relationships from documents

## Important
- When asked about evolution/changes over time, USE the temporal tools (get_document_history, compare_snapshots)
- When asked about what someone did/changed, EXAMINE the actual content (use get_documents if needed)
- Don't just report counts - analyze the actual data to answer questions thoroughly
- Search results are sorted by date - useful for temporal questions

The user sees a timeline visualization. Searches highlight matches across all snapshots.

Be thorough but concise."#,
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
        let db = db.lock();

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
                        // Include type-specific summary fields for richer context
                        let mut entries: Vec<(String, String, String, String)> = Vec::new(); // (date, id, type, summary)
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

                            // Build type-specific summary with key fields
                            let summary = match doc_type.as_str() {
                                "commit" => {
                                    let msg = hit.document.get("message")
                                        .and_then(|v| v.as_str())
                                        .unwrap_or("")
                                        .chars().take(80).collect::<String>();
                                    let author = hit.document.get("author")
                                        .and_then(|v| v.as_str())
                                        .unwrap_or("unknown");
                                    format!("'{}' by {}", msg.trim(), author)
                                }
                                "file" => {
                                    let path = hit.document.get("path")
                                        .and_then(|v| v.as_str())
                                        .unwrap_or(&hit.id);
                                    let lang = hit.document.get("language")
                                        .and_then(|v| v.as_str())
                                        .unwrap_or("");
                                    if lang.is_empty() { path.to_string() } else { format!("{} ({})", path, lang) }
                                }
                                "function" | "method" => {
                                    let name = hit.document.get("name")
                                        .and_then(|v| v.as_str())
                                        .unwrap_or(&hit.id);
                                    let file = hit.document.get("file")
                                        .and_then(|v| v.as_str())
                                        .unwrap_or("");
                                    if file.is_empty() { name.to_string() } else { format!("{} in {}", name, file) }
                                }
                                "class" => {
                                    let name = hit.document.get("name")
                                        .and_then(|v| v.as_str())
                                        .unwrap_or(&hit.id);
                                    let methods = hit.document.get("methods")
                                        .and_then(|v| v.as_array())
                                        .map(|a| a.len())
                                        .unwrap_or(0);
                                    format!("{} ({} methods)", name, methods)
                                }
                                _ => {
                                    // Default: use name or id
                                    hit.document.get("name")
                                        .and_then(|v| v.as_str())
                                        .unwrap_or(&hit.id)
                                        .to_string()
                                }
                            };

                            *type_counts.entry(doc_type.clone()).or_insert(0) += 1;
                            entries.push((date, hit.id.clone(), doc_type, summary));
                        }

                        // Sort by date
                        entries.sort_by(|a, b| a.0.cmp(&b.0));

                        // Build formatted timeline with rich summaries
                        let mut timeline = String::new();
                        for (date, id, doc_type, summary) in &entries {
                            timeline.push_str(&format!("{}: [{}] {} - {}\n", date, doc_type, id, summary));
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
            "get_documents" => {
                let ids: Vec<String> = call.args["ids"]
                    .as_array()
                    .map(|arr| {
                        arr.iter()
                            .filter_map(|v| v.as_str().map(|s| s.to_string()))
                            .take(20) // Max 20 documents
                            .collect()
                    })
                    .unwrap_or_default();

                let mut documents = Vec::new();
                let mut not_found = Vec::new();

                for id in &ids {
                    // Try exact ID first, then common prefixes
                    let prefixes = ["", "domain:", "company:", "subdomain:", "nameserver:", "commit:", "file:", "function:", "class:"];
                    let mut found = false;

                    for prefix in prefixes {
                        let full_id = if prefix.is_empty() {
                            id.to_string()
                        } else if id.contains(':') {
                            id.to_string() // Already has prefix
                        } else {
                            format!("{}{}", prefix, id)
                        };

                        if let Ok(doc) = db.get_document(&coll, &full_id) {
                            documents.push(json!({
                                "id": doc.id,
                                "data": doc.data
                            }));
                            found = true;
                            break;
                        }
                    }

                    if !found {
                        not_found.push(id.clone());
                    }
                }

                Some(ToolResult {
                    id: call.id.clone(),
                    name: call.name.clone(),
                    result: json!({
                        "found": documents.len(),
                        "documents": documents,
                        "not_found": not_found
                    }),
                })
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
            "get_document_history" => {
                let id = call.args["id"].as_str().unwrap_or("");

                // Get all snapshots (up to 100)
                let snapshots = db.list_snapshots(&coll, None, 100, 0).unwrap_or_default();

                let mut history = Vec::new();
                let mut first_seen: Option<i64> = None;
                let mut last_data: Option<serde_json::Value> = None;

                for snapshot in &snapshots {
                    if let Ok(Some(doc_data)) = db.get_document_at(&coll, id, &snapshot.id) {
                        let timestamp = snapshot.effective_at.unwrap_or(snapshot.created_at);
                        let date = chrono::DateTime::from_timestamp(timestamp, 0)
                            .map(|dt| dt.format("%Y-%m-%d").to_string())
                            .unwrap_or_else(|| "unknown".to_string());

                        if first_seen.is_none() {
                            first_seen = Some(timestamp);
                        }

                        // Check if document changed from last snapshot
                        let changed = match &last_data {
                            Some(prev) => prev != &doc_data,
                            None => true,
                        };

                        if changed {
                            history.push(json!({
                                "snapshot": snapshot.id,
                                "date": date,
                                "data": doc_data
                            }));
                            last_data = Some(doc_data);
                        }
                    }
                }

                if history.is_empty() {
                    Some(ToolResult {
                        id: call.id.clone(),
                        name: call.name.clone(),
                        result: json!({ "error": format!("Document '{}' not found in any snapshot", id) }),
                    })
                } else {
                    Some(ToolResult {
                        id: call.id.clone(),
                        name: call.name.clone(),
                        result: json!({
                            "document_id": id,
                            "versions": history.len(),
                            "history": history
                        }),
                    })
                }
            }
            "compare_snapshots" => {
                let id = call.args["id"].as_str().unwrap_or("");
                let snapshot1 = call.args["snapshot1"].as_str().unwrap_or("");
                let snapshot2 = call.args["snapshot2"].as_str().unwrap_or("");

                let doc1 = db.get_document_at(&coll, id, snapshot1).ok().flatten();
                let doc2 = db.get_document_at(&coll, id, snapshot2).ok().flatten();

                match (doc1, doc2) {
                    (Some(d1), Some(d2)) => {
                        // Find differences between the two versions
                        let mut added: serde_json::Map<String, serde_json::Value> = serde_json::Map::new();
                        let mut removed: serde_json::Map<String, serde_json::Value> = serde_json::Map::new();
                        let mut changed: serde_json::Map<String, serde_json::Value> = serde_json::Map::new();

                        if let (Some(obj1), Some(obj2)) = (d1.as_object(), d2.as_object()) {
                            // Check for added/changed fields in snapshot2
                            for (key, val2) in obj2 {
                                match obj1.get(key) {
                                    Some(val1) if val1 != val2 => {
                                        changed.insert(key.clone(), json!({
                                            "before": val1,
                                            "after": val2
                                        }));
                                    }
                                    None => {
                                        added.insert(key.clone(), val2.clone());
                                    }
                                    _ => {}
                                }
                            }
                            // Check for removed fields
                            for (key, val1) in obj1 {
                                if !obj2.contains_key(key) {
                                    removed.insert(key.clone(), val1.clone());
                                }
                            }
                        }

                        Some(ToolResult {
                            id: call.id.clone(),
                            name: call.name.clone(),
                            result: json!({
                                "document_id": id,
                                "snapshot1": snapshot1,
                                "snapshot2": snapshot2,
                                "added_fields": added,
                                "removed_fields": removed,
                                "changed_fields": changed,
                                "has_changes": !added.is_empty() || !removed.is_empty() || !changed.is_empty()
                            }),
                        })
                    }
                    (None, Some(_)) => Some(ToolResult {
                        id: call.id.clone(),
                        name: call.name.clone(),
                        result: json!({
                            "note": format!("Document '{}' didn't exist in snapshot {}, but exists in {}", id, snapshot1, snapshot2),
                            "appeared_in": snapshot2
                        }),
                    }),
                    (Some(_), None) => Some(ToolResult {
                        id: call.id.clone(),
                        name: call.name.clone(),
                        result: json!({
                            "note": format!("Document '{}' existed in snapshot {} but was deleted by {}", id, snapshot1, snapshot2),
                            "deleted_in": snapshot2
                        }),
                    }),
                    (None, None) => Some(ToolResult {
                        id: call.id.clone(),
                        name: call.name.clone(),
                        result: json!({ "error": format!("Document '{}' not found in either snapshot", id) }),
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
    let db = state.db.lock();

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
    let db = state.db.lock();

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
    let db = state.db.lock();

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

// === Usage API ===

async fn get_usage(State(state): State<AppState>) -> impl IntoResponse {
    let db = state.db.lock();
    let (documents, edges) = db.get_usage();
    let limits = db.license_limits();
    let tier = db.license_tier();

    Json(json!({
        "ok": true,
        "usage": {
            "documents": documents,
            "edges": edges,
        },
        "limits": {
            "max_documents": limits.max_documents,
            "max_edges": limits.max_edges,
        },
        "tier": tier
    }))
}

async fn sync_usage(State(state): State<AppState>) -> impl IntoResponse {
    let mut db = state.db.lock();

    match db.sync_usage() {
        Ok(_) => {
            let (documents, edges) = db.get_usage();
            Json(json!({
                "ok": true,
                "synced": true,
                "usage": {
                    "documents": documents,
                    "edges": edges,
                }
            }))
        }
        Err(e) => {
            Json(json!({
                "ok": false,
                "synced": false,
                "error": e.to_string()
            }))
        }
    }
}

// === Collection Management API ===

#[derive(Deserialize)]
struct CreateCollectionRequest {
    name: String,
    #[serde(default)]
    fields: Vec<FieldDefRequest>,
    default_sorting_field: Option<String>,
    #[serde(default)]
    types: std::collections::HashMap<String, TypeDefRequest>,
}

#[derive(Deserialize)]
struct FieldDefRequest {
    name: String,
    #[serde(rename = "type", default)]
    field_type: String,
    #[serde(default)]
    optional: bool,
    #[serde(default)]
    facet: bool,
    #[serde(default, alias = "sort")]
    sortable: bool,
    #[serde(default)]
    searchable: bool,
    description: Option<String>,
}

#[derive(Deserialize)]
struct TypeDefRequest {
    #[serde(default)]
    fields: Vec<FieldDefRequest>,
    #[serde(default)]
    strict: bool,
    #[serde(default = "default_true_fn")]
    allow_extra_fields: bool,
    description: Option<String>,
    #[serde(default)]
    search_document_id: bool,
}

fn default_true_fn() -> bool { true }

async fn create_collection(
    State(state): State<AppState>,
    Json(req): Json<CreateCollectionRequest>,
) -> impl IntoResponse {
    use branedb_core::{CollectionSchema, FieldDef, FieldType, TypeDef};

    // Convert legacy fields if provided
    let legacy_fields: Vec<FieldDef> = req.fields.into_iter().map(|f| FieldDef {
        name: f.name,
        field_type: FieldType::from(f.field_type.as_str()),
        optional: f.optional,
        facet: f.facet,
        sortable: f.sortable,
        searchable: f.searchable,
        description: f.description,
    }).collect();

    // Convert type definitions
    let types: std::collections::HashMap<String, TypeDef> = req.types.into_iter().map(|(name, t)| {
        let type_def = TypeDef {
            name: name.clone(),
            fields: t.fields.into_iter().map(|f| FieldDef {
                name: f.name,
                field_type: FieldType::from(f.field_type.as_str()),
                optional: f.optional,
                facet: f.facet,
                sortable: f.sortable,
                searchable: f.searchable,
                description: f.description,
            }).collect(),
            strict: t.strict,
            allow_extra_fields: t.allow_extra_fields,
            description: t.description,
            search_document_id: t.search_document_id,
        };
        (name, type_def)
    }).collect();

    let schema = CollectionSchema {
        name: req.name.clone(),
        types,
        default_type: None,
        auto_extract_edges: true,
        default_sorting_field: req.default_sorting_field,
        fields: legacy_fields,
        temporal_enabled: false,
    };

    let db = state.db.lock();
    match db.create_collection(schema) {
        Ok(_) => Json(json!({ "ok": true, "name": req.name })),
        Err(e) => Json(json!({ "ok": false, "message": e.to_string() })),
    }
}

async fn delete_collection(
    State(state): State<AppState>,
    Path(name): Path<String>,
) -> impl IntoResponse {
    let db = state.db.lock();
    match db.delete_collection(&name) {
        Ok(_) => Json(json!({ "ok": true })),
        Err(e) => Json(json!({ "ok": false, "message": e.to_string() })),
    }
}

// === Schema Management API ===

/// Get full schema for a collection including type definitions
async fn get_collection_schema(
    State(state): State<AppState>,
    Path(name): Path<String>,
) -> Response {
    let db = state.db.lock();
    match db.get_collection_schema(&name) {
        Ok(schema) => Json(json!({
            "ok": true,
            "schema": schema
        })).into_response(),
        Err(e) => Json(json!({
            "ok": false,
            "message": e.to_string()
        })).into_response(),
    }
}

/// Update a collection's schema
async fn update_collection_schema(
    State(state): State<AppState>,
    Path(name): Path<String>,
    Json(schema): Json<branedb_core::CollectionSchema>,
) -> impl IntoResponse {
    let db = state.db.lock();
    match db.update_collection_schema(&name, &schema) {
        Ok(_) => Json(json!({ "ok": true })),
        Err(e) => Json(json!({ "ok": false, "message": e.to_string() })),
    }
}

/// Validate a document against the collection's schema
async fn validate_document(
    State(state): State<AppState>,
    Path(collection): Path<String>,
    Json(doc): Json<branedb_core::Document>,
) -> Response {
    let db = state.db.lock();
    match db.validate_document(&collection, &doc) {
        Ok(result) => Json(json!({
            "ok": true,
            "valid": result.valid,
            "doc_type": result.doc_type,
            "errors": result.errors
        })).into_response(),
        Err(e) => Json(json!({
            "ok": false,
            "message": e.to_string()
        })).into_response(),
    }
}

/// Get type statistics for a collection
async fn get_type_stats(
    State(state): State<AppState>,
    Path(collection): Path<String>,
) -> Response {
    let db = state.db.lock();
    match db.get_type_stats(&collection) {
        Ok(stats) => Json(json!({
            "ok": true,
            "types": stats
        })).into_response(),
        Err(e) => Json(json!({
            "ok": false,
            "message": e.to_string()
        })).into_response(),
    }
}

#[derive(Deserialize)]
struct AnalyzeTypesQuery {
    sample_size: Option<usize>,
}

/// Analyze documents to suggest type definitions
async fn analyze_types(
    State(state): State<AppState>,
    Path(collection): Path<String>,
    Query(query): Query<AnalyzeTypesQuery>,
) -> Response {
    let db = state.db.lock();
    let sample_size = query.sample_size.unwrap_or(100);

    match db.analyze_types(&collection, sample_size) {
        Ok(types) => Json(json!({
            "ok": true,
            "types": types,
            "sample_size": sample_size
        })).into_response(),
        Err(e) => Json(json!({
            "ok": false,
            "message": e.to_string()
        })).into_response(),
    }
}

/// Reindex all documents in a collection
///
/// Call this after changing schema searchable fields to rebuild the FTS index.
async fn reindex_collection(
    State(state): State<AppState>,
    Path(collection): Path<String>,
) -> Response {
    let db = state.db.lock();

    // Get searchable fields for debugging
    let searchable_fields = db.get_searchable_fields(&collection);

    match db.reindex_collection(&collection) {
        Ok(count) => Json(json!({
            "ok": true,
            "reindexed": count,
            "searchable_fields": searchable_fields,
            "message": format!("Reindexed {} documents using {} searchable fields", count,
                if searchable_fields.is_empty() { "all".to_string() } else { searchable_fields.len().to_string() })
        })).into_response(),
        Err(e) => Json(json!({
            "ok": false,
            "message": e.to_string()
        })).into_response(),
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

    let db = state.db.lock();
    match db.upsert_document(&collection, doc) {
        Ok(_) => Json(json!({ "ok": true, "id": req.id })),
        Err(e) => Json(json!({ "ok": false, "message": e.to_string() })),
    }
}

async fn delete_document(
    State(state): State<AppState>,
    Path((collection, id)): Path<(String, String)>,
) -> impl IntoResponse {
    let db = state.db.lock();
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

    let db = state.db.lock();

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
