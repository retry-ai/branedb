use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    response::Json,
    routing::{get, post},
    Router,
};
use branedb_core::{
    Brane, BulkImportOptions, CollectionSchema, Document, ExpandOptions, SearchOptions,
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
