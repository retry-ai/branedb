use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    response::Json,
    routing::{get, post},
    Router,
};
use branedb_core::{
    Brane, BulkImportOptions, CollectionSchema, CommitSnapshotOptions, Document, ExpandOptions,
    ExpandWithHistoryOptions, SearchOptions,
};
use serde::Deserialize;
use serde_json::{json, Value};
use std::sync::{Arc, Mutex};
use tower_http::cors::CorsLayer;

type AppState = Arc<Mutex<Brane>>;

#[tokio::main]
async fn main() {
    let args: Vec<String> = std::env::args().collect();
    let db_path = args.get(1).map(|s| s.as_str()).unwrap_or(":memory:");
    let port: u16 = args.get(2).and_then(|s| s.parse().ok()).unwrap_or(8108);

    println!("Opening database: {}", db_path);
    let db = Brane::open(db_path).expect("Failed to open database");
    let state: AppState = Arc::new(Mutex::new(db));

    let app = Router::new()
        // Health
        .route("/health", get(health))
        // Collections
        .route(
            "/collections",
            get(list_collections).post(create_collection),
        )
        .route(
            "/collections/:name",
            get(get_collection).delete(delete_collection),
        )
        // Documents
        .route("/collections/:collection/documents", post(create_document))
        .route(
            "/collections/:collection/documents/search",
            get(search_documents),
        )
        .route(
            "/collections/:collection/documents/import",
            post(import_documents),
        )
        .route(
            "/collections/:collection/documents/:id",
            get(get_document)
                .delete(delete_document)
                .patch(update_document),
        )
        // Graph
        .route("/collections/:collection/graph/expand", post(graph_expand))
        .route(
            "/collections/:collection/graph/traverse",
            post(graph_traverse),
        )
        .route(
            "/collections/:collection/graph/pagerank",
            post(compute_pagerank).get(get_top_pagerank),
        )
        // Facets
        .route("/collections/:collection/facets", get(get_facets))
        // Temporal operations
        .route(
            "/collections/:collection/temporal",
            post(enable_temporal).delete(disable_temporal),
        )
        .route(
            "/collections/:collection/temporal/status",
            get(get_temporal_status),
        )
        .route(
            "/collections/:collection/snapshots",
            get(list_snapshots).post(commit_snapshot),
        )
        .route(
            "/collections/:collection/snapshots/at-time",
            get(get_snapshot_at_time),
        )
        .route(
            "/collections/:collection/snapshots/:snapshot_id",
            get(get_snapshot),
        )
        .route(
            "/collections/:collection/snapshots/:snapshot_id/documents",
            get(list_documents_at),
        )
        .route(
            "/collections/:collection/snapshots/:snapshot_id/documents/:doc_id",
            get(get_document_at),
        )
        .route(
            "/collections/:collection/snapshots/:snapshot_id/search",
            get(search_at),
        )
        .route(
            "/collections/:collection/snapshots/:snapshot_id/graph/expand",
            post(expand_at),
        )
        .route(
            "/collections/:collection/snapshots/:snapshot_id/reports",
            get(list_snapshot_reports).post(set_snapshot_report),
        )
        .route(
            "/collections/:collection/snapshots/:snapshot_id/reports/:report_type",
            get(get_snapshot_report),
        )
        .route(
            "/collections/:collection/delta/:from_snapshot/:to_snapshot",
            get(get_delta),
        )
        .route(
            "/collections/:collection/delta/:from_snapshot/:to_snapshot/reports",
            get(list_delta_reports).post(set_delta_report),
        )
        .route(
            "/collections/:collection/delta/:from_snapshot/:to_snapshot/reports/:report_type",
            get(get_delta_report),
        )
        .route(
            "/collections/:collection/timeline/:doc_id",
            get(get_timeline),
        )
        .route("/collections/:collection/ghosts", get(get_ghost_nodes))
        .route(
            "/collections/:collection/graph/expand-with-history",
            post(expand_with_history),
        )
        .layer(CorsLayer::permissive())
        .with_state(state);

    let addr = format!("0.0.0.0:{}", port);
    println!("BraneDB server listening on http://{}", addr);

    let listener = tokio::net::TcpListener::bind(&addr).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}

// Error handling
struct AppError(branedb_core::Error);

impl From<branedb_core::Error> for AppError {
    fn from(err: branedb_core::Error) -> Self {
        AppError(err)
    }
}

impl axum::response::IntoResponse for AppError {
    fn into_response(self) -> axum::response::Response {
        let (status, message) = match &self.0 {
            branedb_core::Error::NotFound(msg) => (StatusCode::NOT_FOUND, msg.clone()),
            branedb_core::Error::InvalidSchema(msg) => (StatusCode::BAD_REQUEST, msg.clone()),
            _ => (StatusCode::INTERNAL_SERVER_ERROR, self.0.to_string()),
        };
        (status, Json(json!({ "error": true, "message": message }))).into_response()
    }
}

// Health
async fn health() -> Json<Value> {
    Json(json!({ "ok": true, "version": env!("CARGO_PKG_VERSION") }))
}

// Collections
async fn list_collections(State(db): State<AppState>) -> Result<Json<Value>, AppError> {
    let db = db.lock().unwrap();
    let collections = db.list_collections()?;
    Ok(Json(json!(collections)))
}

async fn create_collection(
    State(db): State<AppState>,
    Json(schema): Json<CollectionSchema>,
) -> Result<Json<Value>, AppError> {
    let db = db.lock().unwrap();
    let name = schema.name.clone();
    db.create_collection(schema)?;
    Ok(Json(json!({ "ok": true, "name": name })))
}

async fn get_collection(
    State(db): State<AppState>,
    Path(name): Path<String>,
) -> Result<Json<Value>, AppError> {
    let db = db.lock().unwrap();
    let info = db.get_collection(&name)?;
    Ok(Json(json!(info)))
}

async fn delete_collection(
    State(db): State<AppState>,
    Path(name): Path<String>,
) -> Result<Json<Value>, AppError> {
    let db = db.lock().unwrap();
    db.delete_collection(&name)?;
    Ok(Json(json!({ "ok": true })))
}

// Documents
#[derive(Deserialize)]
struct CreateDocumentBody {
    id: String,
    #[serde(flatten)]
    data: Value,
}

async fn create_document(
    State(db): State<AppState>,
    Path(collection): Path<String>,
    Json(body): Json<CreateDocumentBody>,
) -> Result<Json<Value>, AppError> {
    let db = db.lock().unwrap();
    let doc = Document {
        id: body.id.clone(),
        data: body.data,
    };
    db.insert_document(&collection, doc)?;
    Ok(Json(json!({ "ok": true, "id": body.id })))
}

async fn get_document(
    State(db): State<AppState>,
    Path((collection, id)): Path<(String, String)>,
) -> Result<Json<Value>, AppError> {
    let db = db.lock().unwrap();
    let doc = db.get_document(&collection, &id)?;
    Ok(Json(json!(doc)))
}

async fn update_document(
    State(db): State<AppState>,
    Path((collection, id)): Path<(String, String)>,
    Json(data): Json<Value>,
) -> Result<Json<Value>, AppError> {
    let db = db.lock().unwrap();
    let doc = Document {
        id: id.clone(),
        data,
    };
    db.upsert_document(&collection, doc)?;
    Ok(Json(json!({ "ok": true, "id": id })))
}

async fn delete_document(
    State(db): State<AppState>,
    Path((collection, id)): Path<(String, String)>,
) -> Result<Json<Value>, AppError> {
    let db = db.lock().unwrap();
    db.delete_document(&collection, &id)?;
    Ok(Json(json!({ "ok": true })))
}

#[derive(Deserialize)]
struct ImportBody {
    documents: Vec<CreateDocumentBody>,
    /// Batch size for transaction commits (default: 1000)
    #[serde(default)]
    batch_size: Option<usize>,
    /// Whether to insert (fail on duplicate) or upsert (update on duplicate)
    /// Default is "upsert" for backwards compatibility
    #[serde(default)]
    action: Option<String>,
}

async fn import_documents(
    State(db): State<AppState>,
    Path(collection): Path<String>,
    Json(body): Json<ImportBody>,
) -> Result<Json<Value>, AppError> {
    let db = db.lock().unwrap();

    // Convert documents to the internal format
    let documents: Vec<Document> = body
        .documents
        .into_iter()
        .map(|item| Document {
            id: item.id,
            data: item.data,
        })
        .collect();

    let options = BulkImportOptions {
        batch_size: body.batch_size,
        continue_on_error: true,
        return_errors: true,
    };

    // Use insert or upsert based on action parameter
    let result = if body.action.as_deref() == Some("insert") {
        db.bulk_insert_documents(&collection, documents, &options)?
    } else {
        // Default to upsert for backwards compatibility
        db.bulk_upsert_documents(&collection, documents, &options)?
    };

    // Convert errors to JSON format
    let errors: Vec<Value> = result
        .errors
        .into_iter()
        .map(|e| json!({ "id": e.id, "error": e.error }))
        .collect();

    Ok(Json(json!({
        "ok": true,
        "imported": result.imported,
        "failed": result.failed,
        "import_time_ms": result.import_time_ms,
        "errors": errors
    })))
}

// Search
#[derive(Deserialize)]
struct SearchQuery {
    q: String,
    query_by: Option<String>,
    filter_by: Option<String>,
    sort_by: Option<String>,
    #[serde(rename = "per_page")]
    limit: Option<usize>,
    page: Option<usize>,
}

async fn search_documents(
    State(db): State<AppState>,
    Path(collection): Path<String>,
    Query(query): Query<SearchQuery>,
) -> Result<Json<Value>, AppError> {
    let db = db.lock().unwrap();

    let page = query.page.unwrap_or(1);
    let limit = query.limit.unwrap_or(20);
    let offset = (page - 1) * limit;

    let options = SearchOptions {
        query_by: query
            .query_by
            .map(|s| s.split(',').map(|s| s.trim().to_string()).collect())
            .unwrap_or_default(),
        filter_by: query.filter_by,
        sort_by: query.sort_by,
        limit: Some(limit),
        offset: Some(offset),
    };

    let result = db.search(&collection, &query.q, options)?;

    Ok(Json(json!({
        "found": result.found,
        "hits": result.hits,
        "page": page,
        "search_time_ms": result.search_time_ms
    })))
}

// Graph
#[derive(Deserialize)]
struct ExpandBody {
    seeds: Vec<String>,
    depth: Option<usize>,
    edge_types: Option<Vec<String>>,
    max_nodes: Option<usize>,
}

async fn graph_expand(
    State(db): State<AppState>,
    Path(collection): Path<String>,
    Json(body): Json<ExpandBody>,
) -> Result<Json<Value>, AppError> {
    let db = db.lock().unwrap();
    let options = ExpandOptions {
        depth: body.depth.unwrap_or(1),
        edge_types: body.edge_types,
        max_nodes: body.max_nodes,
    };
    let result = db.expand(&collection, &body.seeds, options)?;
    Ok(Json(json!(result)))
}

#[derive(Deserialize)]
struct TraverseBody {
    seeds: Vec<String>,
    pattern: String,
    max_results: Option<usize>,
}

async fn graph_traverse(
    State(db): State<AppState>,
    Path(collection): Path<String>,
    Json(body): Json<TraverseBody>,
) -> Result<Json<Value>, AppError> {
    let db = db.lock().unwrap();
    let result = db.traverse(&collection, &body.seeds, &body.pattern, body.max_results)?;
    Ok(Json(json!(result)))
}

#[derive(Deserialize)]
struct PagerankBody {
    damping: Option<f64>,
    iterations: Option<u32>,
}

async fn compute_pagerank(
    State(db): State<AppState>,
    Path(collection): Path<String>,
    Json(body): Json<PagerankBody>,
) -> Result<Json<Value>, AppError> {
    let db = db.lock().unwrap();
    db.compute_pagerank(&collection, body.damping, body.iterations)?;
    Ok(Json(json!({ "ok": true })))
}

#[derive(Deserialize)]
struct PagerankQuery {
    limit: Option<usize>,
}

async fn get_top_pagerank(
    State(db): State<AppState>,
    Path(collection): Path<String>,
    Query(query): Query<PagerankQuery>,
) -> Result<Json<Value>, AppError> {
    let db = db.lock().unwrap();
    let results = db.top_by_pagerank(&collection, query.limit.unwrap_or(10))?;
    Ok(Json(json!({
        "results": results.iter().map(|(id, rank)| json!({ "id": id, "rank": rank })).collect::<Vec<_>>()
    })))
}

// Facets
#[derive(Deserialize)]
struct FacetQuery {
    fields: String,
    filter_by: Option<String>,
}

async fn get_facets(
    State(db): State<AppState>,
    Path(collection): Path<String>,
    Query(query): Query<FacetQuery>,
) -> Result<Json<Value>, AppError> {
    let db = db.lock().unwrap();
    let fields: Vec<String> = query
        .fields
        .split(',')
        .map(|s| s.trim().to_string())
        .collect();
    let facets = db.facets(&collection, &fields, query.filter_by.as_deref())?;
    Ok(Json(json!(facets)))
}

// ==========================================
// Temporal operations
// ==========================================

// Enable temporal features
async fn enable_temporal(
    State(db): State<AppState>,
    Path(collection): Path<String>,
) -> Result<Json<Value>, AppError> {
    let db = db.lock().unwrap();
    db.enable_temporal(&collection)?;
    Ok(Json(
        json!({ "ok": true, "message": "Temporal features enabled" }),
    ))
}

// Disable temporal features
async fn disable_temporal(
    State(db): State<AppState>,
    Path(collection): Path<String>,
) -> Result<Json<Value>, AppError> {
    let db = db.lock().unwrap();
    db.disable_temporal(&collection)?;
    Ok(Json(
        json!({ "ok": true, "message": "Temporal features disabled" }),
    ))
}

// Check temporal status
async fn get_temporal_status(
    State(db): State<AppState>,
    Path(collection): Path<String>,
) -> Result<Json<Value>, AppError> {
    let db = db.lock().unwrap();
    let enabled = db.has_temporal(&collection)?;
    Ok(Json(json!({ "enabled": enabled })))
}

// Commit a new snapshot
#[derive(Deserialize)]
struct CommitSnapshotBody {
    name: Option<String>,
    description: Option<String>,
    metadata: Option<Value>,
}

async fn commit_snapshot(
    State(db): State<AppState>,
    Path(collection): Path<String>,
    Json(body): Json<CommitSnapshotBody>,
) -> Result<Json<Value>, AppError> {
    let db = db.lock().unwrap();
    let options = CommitSnapshotOptions {
        name: body.name,
        description: body.description,
        metadata: body.metadata,
    };
    let snapshot_id = db.commit_snapshot(&collection, &options)?;
    Ok(Json(json!({ "ok": true, "snapshot_id": snapshot_id })))
}

// List snapshots
#[derive(Deserialize)]
struct ListSnapshotsQuery {
    branch: Option<String>,
    limit: Option<usize>,
    offset: Option<usize>,
}

async fn list_snapshots(
    State(db): State<AppState>,
    Path(collection): Path<String>,
    Query(query): Query<ListSnapshotsQuery>,
) -> Result<Json<Value>, AppError> {
    let db = db.lock().unwrap();
    let snapshots = db.list_snapshots(
        &collection,
        query.branch.as_deref(),
        query.limit.unwrap_or(100),
        query.offset.unwrap_or(0),
    )?;
    Ok(Json(json!(snapshots)))
}

// Get snapshot by ID
async fn get_snapshot(
    State(db): State<AppState>,
    Path((collection, snapshot_id)): Path<(String, String)>,
) -> Result<Json<Value>, AppError> {
    let db = db.lock().unwrap();
    let snapshot = db.get_snapshot(&collection, &snapshot_id)?;
    Ok(Json(json!(snapshot)))
}

// Get snapshot at time
#[derive(Deserialize)]
struct AtTimeQuery {
    timestamp: i64,
}

async fn get_snapshot_at_time(
    State(db): State<AppState>,
    Path(collection): Path<String>,
    Query(query): Query<AtTimeQuery>,
) -> Result<Json<Value>, AppError> {
    let db = db.lock().unwrap();
    let snapshot = db.get_snapshot_at_time(&collection, query.timestamp)?;
    Ok(Json(json!(snapshot)))
}

// List documents at snapshot
#[derive(Deserialize)]
struct PaginationQuery {
    limit: Option<u32>,
    offset: Option<u32>,
}

async fn list_documents_at(
    State(db): State<AppState>,
    Path((collection, snapshot_id)): Path<(String, String)>,
    Query(query): Query<PaginationQuery>,
) -> Result<Json<Value>, AppError> {
    let db = db.lock().unwrap();
    let docs = db.list_documents_at(
        &collection,
        &snapshot_id,
        query.limit.unwrap_or(100),
        query.offset.unwrap_or(0),
    )?;
    Ok(Json(json!(docs)))
}

// Get document at snapshot
async fn get_document_at(
    State(db): State<AppState>,
    Path((collection, snapshot_id, doc_id)): Path<(String, String, String)>,
) -> Result<Json<Value>, AppError> {
    let db = db.lock().unwrap();
    let doc = db.get_document_at(&collection, &doc_id, &snapshot_id)?;
    match doc {
        Some(d) => Ok(Json(json!({ "id": doc_id, "data": d }))),
        None => Err(AppError(branedb_core::Error::NotFound(format!(
            "Document '{}' not found at snapshot '{}'",
            doc_id, snapshot_id
        )))),
    }
}

// Search at snapshot
async fn search_at(
    State(db): State<AppState>,
    Path((collection, snapshot_id)): Path<(String, String)>,
    Query(query): Query<SearchQuery>,
) -> Result<Json<Value>, AppError> {
    let db = db.lock().unwrap();

    let page = query.page.unwrap_or(1);
    let limit = query.limit.unwrap_or(20);
    let offset = (page - 1) * limit;

    let options = SearchOptions {
        query_by: query
            .query_by
            .map(|s| s.split(',').map(|s| s.trim().to_string()).collect())
            .unwrap_or_default(),
        filter_by: query.filter_by,
        sort_by: query.sort_by,
        limit: Some(limit),
        offset: Some(offset),
    };

    let result = db.search_at(&collection, &query.q, &snapshot_id, options)?;

    Ok(Json(json!({
        "found": result.found,
        "hits": result.hits,
        "page": page,
        "search_time_ms": result.search_time_ms
    })))
}

// Expand at snapshot
async fn expand_at(
    State(db): State<AppState>,
    Path((collection, snapshot_id)): Path<(String, String)>,
    Json(body): Json<ExpandBody>,
) -> Result<Json<Value>, AppError> {
    let db = db.lock().unwrap();
    let options = ExpandOptions {
        depth: body.depth.unwrap_or(1),
        edge_types: body.edge_types,
        max_nodes: body.max_nodes,
    };
    let result = db.expand_at(&collection, &body.seeds, &snapshot_id, options)?;
    Ok(Json(json!(result)))
}

// Get delta between snapshots
async fn get_delta(
    State(db): State<AppState>,
    Path((collection, from_snapshot, to_snapshot)): Path<(String, String, String)>,
) -> Result<Json<Value>, AppError> {
    let db = db.lock().unwrap();
    let delta = db.get_delta(&collection, &from_snapshot, &to_snapshot)?;
    Ok(Json(json!(delta)))
}

// Get timeline for a document
#[derive(Deserialize)]
struct TimelineQuery {
    include_data: Option<bool>,
}

async fn get_timeline(
    State(db): State<AppState>,
    Path((collection, doc_id)): Path<(String, String)>,
    Query(query): Query<TimelineQuery>,
) -> Result<Json<Value>, AppError> {
    let db = db.lock().unwrap();
    let timeline = db.get_timeline(&collection, &doc_id, query.include_data.unwrap_or(false))?;
    Ok(Json(json!(timeline)))
}

// Get ghost nodes
#[derive(Deserialize)]
struct GhostQuery {
    seeds: Option<String>,
}

async fn get_ghost_nodes(
    State(db): State<AppState>,
    Path(collection): Path<String>,
    Query(query): Query<GhostQuery>,
) -> Result<Json<Value>, AppError> {
    let db = db.lock().unwrap();

    let ghosts = if let Some(seeds_str) = query.seeds {
        let seed_ids: Vec<String> = seeds_str.split(',').map(|s| s.trim().to_string()).collect();
        db.get_related_ghosts(&collection, &seed_ids)?
    } else {
        db.get_ghost_nodes(&collection)?
    };

    Ok(Json(json!(ghosts)))
}

// Expand with history
#[derive(Deserialize)]
struct ExpandWithHistoryBody {
    seeds: Vec<String>,
    depth: Option<usize>,
    edge_types: Option<Vec<String>>,
    max_nodes: Option<usize>,
    snapshot_range: Option<(String, String)>,
    include_ghosts: Option<bool>,
    include_deltas: Option<bool>,
}

async fn expand_with_history(
    State(db): State<AppState>,
    Path(collection): Path<String>,
    Json(body): Json<ExpandWithHistoryBody>,
) -> Result<Json<Value>, AppError> {
    let db = db.lock().unwrap();
    let options = ExpandWithHistoryOptions {
        depth: body.depth.unwrap_or(1),
        edge_types: body.edge_types,
        max_nodes: body.max_nodes,
        snapshot_range: body.snapshot_range,
        include_ghosts: body.include_ghosts.unwrap_or(false),
        include_deltas: body.include_deltas.unwrap_or(false),
    };
    let result = db.expand_with_history(&collection, &body.seeds, &options)?;
    Ok(Json(json!(result)))
}

// Snapshot reports
#[derive(Deserialize)]
struct SetReportBody {
    report_type: String,
    content: Value,
}

async fn set_snapshot_report(
    State(db): State<AppState>,
    Path((collection, snapshot_id)): Path<(String, String)>,
    Json(body): Json<SetReportBody>,
) -> Result<Json<Value>, AppError> {
    let db = db.lock().unwrap();
    db.set_snapshot_report(&collection, &snapshot_id, &body.report_type, &body.content)?;
    Ok(Json(json!({ "ok": true })))
}

async fn get_snapshot_report(
    State(db): State<AppState>,
    Path((collection, snapshot_id, report_type)): Path<(String, String, String)>,
) -> Result<Json<Value>, AppError> {
    let db = db.lock().unwrap();
    let report = db.get_snapshot_report(&collection, &snapshot_id, &report_type)?;
    match report {
        Some(r) => Ok(Json(json!(r))),
        None => Err(AppError(branedb_core::Error::NotFound(format!(
            "Report '{}' not found for snapshot '{}'",
            report_type, snapshot_id
        )))),
    }
}

async fn list_snapshot_reports(
    State(db): State<AppState>,
    Path((collection, snapshot_id)): Path<(String, String)>,
) -> Result<Json<Value>, AppError> {
    let db = db.lock().unwrap();
    let reports = db.list_snapshot_reports(&collection, &snapshot_id)?;
    Ok(Json(json!(reports)))
}

// Delta reports
async fn set_delta_report(
    State(db): State<AppState>,
    Path((collection, from_snapshot, to_snapshot)): Path<(String, String, String)>,
    Json(body): Json<SetReportBody>,
) -> Result<Json<Value>, AppError> {
    let db = db.lock().unwrap();
    db.set_delta_report(
        &collection,
        &from_snapshot,
        &to_snapshot,
        &body.report_type,
        &body.content,
    )?;
    Ok(Json(json!({ "ok": true })))
}

async fn get_delta_report(
    State(db): State<AppState>,
    Path((collection, from_snapshot, to_snapshot, report_type)): Path<(
        String,
        String,
        String,
        String,
    )>,
) -> Result<Json<Value>, AppError> {
    let db = db.lock().unwrap();
    let report = db.get_delta_report(&collection, &from_snapshot, &to_snapshot, &report_type)?;
    match report {
        Some(r) => Ok(Json(json!(r))),
        None => Err(AppError(branedb_core::Error::NotFound(format!(
            "Report '{}' not found for delta '{} -> {}'",
            report_type, from_snapshot, to_snapshot
        )))),
    }
}

async fn list_delta_reports(
    State(db): State<AppState>,
    Path((collection, from_snapshot, to_snapshot)): Path<(String, String, String)>,
) -> Result<Json<Value>, AppError> {
    let db = db.lock().unwrap();
    let reports = db.list_delta_reports(&collection, &from_snapshot, &to_snapshot)?;
    Ok(Json(json!(reports)))
}
