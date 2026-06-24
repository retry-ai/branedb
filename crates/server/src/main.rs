use axum::{
    extract::{Path, Query, State},
    http::{header, Method, StatusCode},
    middleware,
    response::{Json, Redirect},
    routing::{get, post},
    Extension, Router,
};
use branedb_core::{
    Brane, BraneBuilder, BulkImportOptions, CollectionSchema, CommitSnapshotOptions, Document,
    Error as BraneError, ExpandOptions, ExpandWithHistoryOptions, SearchOptions,
};
use parking_lot::Mutex;
use serde::Deserialize;
use serde_json::{json, Value};
use std::net::SocketAddr;
use std::sync::Arc;
use tower_http::cors::{AllowOrigin, CorsLayer};

mod admin;
mod auth;
mod csrf;
mod embeddings;
mod generation;
mod llm;
mod rate_limit;
mod reports;

use auth::{AdminAuth, AuthState};
use csrf::csrf_protection_layer;
use embeddings::EmbeddingService;
use generation::GenerationService;
use llm::LlmConfig;
use rate_limit::{RateLimitConfig, RateLimitState};

/// Shared application state
#[derive(Clone)]
pub struct AppState {
    pub db: Arc<Mutex<Brane>>,
    pub auth: AuthState,
    pub llm: LlmConfig,
    pub embeddings: Option<EmbeddingService>,
    pub generation: Option<GenerationService>,
}

/// Returns true if `addr` is a loopback bind (localhost only), i.e. not exposed
/// to the network. Handles the `localhost` alias plus IPv4/IPv6 loopback ranges
/// (127.0.0.0/8, ::1).
fn is_loopback_bind(addr: &str) -> bool {
    if addr.eq_ignore_ascii_case("localhost") {
        return true;
    }
    addr.parse::<std::net::IpAddr>()
        .map(|ip| ip.is_loopback())
        .unwrap_or(false)
}

/// Whether the operator explicitly opted into running open (no auth) on a
/// network-accessible interface via `BRANEDB_ALLOW_OPEN_NETWORK`.
fn allow_open_network() -> bool {
    std::env::var("BRANEDB_ALLOW_OPEN_NETWORK")
        .map(|v| v == "true" || v == "1")
        .unwrap_or(false)
}

#[tokio::main]
async fn main() {
    let args: Vec<String> = std::env::args().collect();
    let db_path = args.get(1).map(|s| s.as_str()).unwrap_or(":memory:");
    let port: u16 = args.get(2).and_then(|s| s.parse().ok()).unwrap_or(8108);

    // Check for admin token in environment only (not CLI args for security)
    let admin_token = std::env::var("BRANEDB_ADMIN_TOKEN").ok();

    // Check if admin UI is enabled (default: true)
    let admin_ui_enabled = std::env::var("BRANEDB_ADMIN_UI")
        .map(|v| v != "false" && v != "0")
        .unwrap_or(true);

    // Bind address. Defaults to loopback (127.0.0.1): the server is open (no
    // token required) on localhost for zero-config desktop/edge use, but is NOT
    // exposed to the network unless the operator opts in explicitly.
    let bind_addr = std::env::var("BRANEDB_BIND").unwrap_or_else(|_| "127.0.0.1".to_string());
    let localhost_only = is_loopback_bind(&bind_addr);

    // Refuse to expose an unauthenticated server on the network. Binding to a
    // non-loopback interface with no admin token requires an explicit opt-in,
    // so network exposure is always a conscious choice rather than a default.
    if !localhost_only && admin_token.is_none() && !allow_open_network() {
        eprintln!(
            "\n❌ Refusing to start: bind address {bind_addr} is network-accessible but no \
             authentication is configured.\n\
             \n\
             Pick one:\n\
             • Set BRANEDB_ADMIN_TOKEN=<token> to require authentication (recommended), or\n\
             • Set BRANEDB_BIND=127.0.0.1 to keep the server on localhost only, or\n\
             • Set BRANEDB_ALLOW_OPEN_NETWORK=true to intentionally run open on the network.\n"
        );
        std::process::exit(1);
    }

    println!("Opening database: {}", db_path);

    let db = BraneBuilder::new()
        .path(db_path)
        .build()
        .expect("Failed to open database");

    // Create app state
    let auth_state = AuthState::new(admin_token.clone(), localhost_only);
    let llm_config = LlmConfig::from_env();
    if llm_config.is_ready() {
        println!(
            "LLM chat enabled with provider: {:?}, model: {}",
            llm_config.provider, llm_config.model
        );
    } else {
        println!("LLM chat disabled (set BRANEDB_GEMINI_API_KEY to enable)");
    }

    // Initialize the embedding service (OpenAI-compatible: local Ollama/llama.cpp
    // or a cloud provider). Enabled when a local base URL is set, or an API key.
    let embedding_service = EmbeddingService::try_from_env();
    if let Some(ref svc) = embedding_service {
        println!(
            "Embedding service enabled (model: {}, endpoint: {})",
            svc.model(),
            svc.base_url()
        );
    } else {
        println!(
            "Embedding service disabled. Set BRANEDB_EMBED_BASE_URL (e.g. \
             http://localhost:11434/v1 for Ollama) or an API key to enable \
             server-side embeddings / semantic search."
        );
    }

    // Initialize the generation service (for memory reports). OpenAI-compatible:
    // local Ollama/llama.cpp or a cloud provider.
    let generation_service = GenerationService::try_from_env();
    if let Some(ref svc) = generation_service {
        println!(
            "Generation service enabled (model: {}, endpoint: {})",
            svc.model(),
            svc.base_url()
        );
    } else {
        println!(
            "Generation service disabled. Set BRANEDB_GEN_BASE_URL (e.g. \
             http://localhost:11434/v1 for Ollama) or an API key to enable \
             memory reports (session/topic summaries)."
        );
    }

    let state = AppState {
        db: Arc::new(Mutex::new(db)),
        auth: auth_state.clone(),
        llm: llm_config,
        embeddings: embedding_service,
        generation: generation_service,
    };

    // Build API routes
    let api_routes = Router::new()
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
        .route(
            "/collections/:collection/documents",
            get(list_documents).post(create_document),
        )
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
        // Embeddings (Semantic Search)
        .route(
            "/collections/:collection/embeddings/:id",
            get(get_embedding)
                .put(store_embedding)
                .delete(delete_embedding),
        )
        .route(
            "/collections/:collection/search/semantic",
            post(semantic_search),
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
        // Report generation (LLM "surface" over memory): generate + store a
        // delta (session) report, or a community (topic) report.
        .route(
            "/collections/:collection/delta/:from_snapshot/:to_snapshot/generate-report",
            post(generate_delta_report_handler),
        )
        .route(
            "/collections/:collection/snapshots/:snapshot_id/generate-topic-report",
            post(generate_topic_report_handler),
        );

    // Build full app with optional admin UI
    let mut app = api_routes;

    if admin_ui_enabled {
        // The admin UI is the Vue SPA, served at /admin alongside the
        // /admin/api/* data endpoints (the SPA's static files are the router's
        // fallback). BRANEDB_UI_DIR overrides the build location.
        let ui_dir = std::env::var("BRANEDB_UI_DIR").unwrap_or_else(|_| "ui/dist".to_string());
        // `nest` strips the prefix, so /admin/ becomes "/" inside the router and
        // the SPA root is served there; redirect the bare /admin (no slash) to it.
        app = app
            .route("/admin", get(|| async { Redirect::temporary("/admin/") }))
            .nest("/admin/", admin::router(&ui_dir));
        if std::path::Path::new(&ui_dir).join("index.html").exists() {
            println!("Admin UI enabled at /admin");
        } else {
            println!("Admin UI not built (run `npm run build` in ui/); /admin/api still available");
        }
    }

    // Configure CORS - use environment variable or default to restrictive
    let cors_origins = std::env::var("BRANEDB_CORS_ORIGINS").ok();
    let cors_layer = if let Some(origins) = cors_origins {
        if origins == "*" {
            CorsLayer::permissive()
        } else {
            let allowed: Vec<_> = origins
                .split(',')
                .filter_map(|s| s.trim().parse().ok())
                .collect();
            CorsLayer::new()
                .allow_origin(AllowOrigin::list(allowed))
                .allow_methods([
                    Method::GET,
                    Method::POST,
                    Method::PUT,
                    Method::PATCH,
                    Method::DELETE,
                ])
                .allow_headers([
                    header::CONTENT_TYPE,
                    header::AUTHORIZATION,
                    header::HeaderName::from_static("x-branedb-api-key"),
                ])
        }
    } else if localhost_only {
        // Permissive for localhost-only development
        CorsLayer::permissive()
    } else {
        // Restrictive by default for network-accessible servers
        CorsLayer::new()
            .allow_methods([
                Method::GET,
                Method::POST,
                Method::PUT,
                Method::PATCH,
                Method::DELETE,
            ])
            .allow_headers([
                header::CONTENT_TYPE,
                header::AUTHORIZATION,
                header::HeaderName::from_static("x-branedb-api-key"),
                header::HeaderName::from_static("x-requested-with"),
            ])
    };

    // Initialize rate limiting
    let rate_limit_config = RateLimitConfig::from_env();
    let rate_limit_state = RateLimitState::new(rate_limit_config.clone());
    if rate_limit_config.enabled {
        println!(
            "Rate limiting: {} requests per {} seconds",
            rate_limit_config.max_requests, rate_limit_config.window_secs
        );
    } else {
        println!("Rate limiting: Disabled");
    }

    // Apply middleware and state (order matters: outermost first)
    let app = app
        .layer(middleware::from_fn(csrf_protection_layer))
        .layer(middleware::from_fn_with_state(auth_state, auth::auth_layer))
        .layer(middleware::from_fn_with_state(
            rate_limit_state,
            rate_limit::rate_limit_layer,
        ))
        .layer(cors_layer)
        .with_state(state);

    let addr = format!("{}:{}", bind_addr, port);
    println!("BraneDB server listening on http://{}", addr);

    // Security warnings. Reaching this point with no token on a network bind
    // means the operator explicitly set BRANEDB_ALLOW_OPEN_NETWORK.
    if !localhost_only && admin_token.is_none() {
        eprintln!(
            "\n⚠️  SECURITY WARNING: Server is accessible on the network WITHOUT authentication"
        );
        eprintln!(
            "   (BRANEDB_ALLOW_OPEN_NETWORK is set). Anyone who can reach this port has full"
        );
        eprintln!(
            "   read/write/admin access. Set BRANEDB_ADMIN_TOKEN to require authentication.\n"
        );
    }

    if !localhost_only {
        eprintln!("⚠️  HTTPS WARNING: Server is running over HTTP on a network interface.");
        eprintln!("   Use a reverse proxy (nginx, caddy) with TLS for production deployments.\n");
    }

    if admin_token.is_some() {
        println!("Authentication: Admin token required");
    } else if localhost_only {
        println!("Authentication: Localhost only (no token required)");
    } else {
        println!("Authentication: Open access (no token configured)");
    }

    let listener = tokio::net::TcpListener::bind(&addr).await.unwrap();
    axum::serve(
        listener,
        app.into_make_service_with_connect_info::<SocketAddr>(),
    )
    .await
    .unwrap();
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
        let (status, code, message) = match &self.0 {
            BraneError::NotFound(msg) => (StatusCode::NOT_FOUND, "NOT_FOUND", msg.clone()),
            BraneError::InvalidSchema(msg) => {
                (StatusCode::BAD_REQUEST, "INVALID_SCHEMA", msg.clone())
            }
            _ => (
                StatusCode::INTERNAL_SERVER_ERROR,
                "INTERNAL_ERROR",
                self.0.to_string(),
            ),
        };
        (
            status,
            Json(json!({ "error": true, "code": code, "message": message })),
        )
            .into_response()
    }
}

// Health
async fn health(State(state): State<AppState>) -> Json<Value> {
    Json(json!({
        "ok": true,
        "version": env!("CARGO_PKG_VERSION"),
        // Surfaced so the SPA can conditionally enable the LLM chat panel.
        "llm_enabled": state.llm.is_ready(),
        "embeddings_enabled": state.embeddings.is_some(),
        "generation_enabled": state.generation.is_some(),
    }))
}

// Collections
async fn list_collections(State(state): State<AppState>) -> Result<Json<Value>, AppError> {
    let db = state.db.lock();
    let collections = db.list_collections()?;
    Ok(Json(json!(collections)))
}

async fn create_collection(
    State(state): State<AppState>,
    Json(schema): Json<CollectionSchema>,
) -> Result<Json<Value>, AppError> {
    let db = state.db.lock();
    let name = schema.name.clone();
    db.create_collection(schema)?;
    Ok(Json(json!({ "ok": true, "name": name })))
}

async fn get_collection(
    State(state): State<AppState>,
    Path(name): Path<String>,
) -> Result<Json<Value>, AppError> {
    let db = state.db.lock();
    let info = db.get_collection(&name)?;
    Ok(Json(json!(info)))
}

async fn delete_collection(
    State(state): State<AppState>,
    Path(name): Path<String>,
) -> Result<Json<Value>, AppError> {
    let db = state.db.lock();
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

async fn list_documents(
    State(state): State<AppState>,
    Path(collection): Path<String>,
    Query(query): Query<PaginationQuery>,
) -> Result<Json<Value>, AppError> {
    let db = state.db.lock();
    let limit = query.limit.unwrap_or(1000) as usize;
    let offset = query.offset.unwrap_or(0) as usize;
    let docs = db.list_documents(&collection, limit, offset)?;
    Ok(Json(json!({
        "documents": docs,
        "count": docs.len()
    })))
}

async fn create_document(
    State(state): State<AppState>,
    Path(collection): Path<String>,
    Json(body): Json<CreateDocumentBody>,
) -> Result<Json<Value>, AppError> {
    let db = state.db.lock();
    let doc = Document {
        id: body.id.clone(),
        data: body.data,
    };
    db.insert_document(&collection, doc)?;
    Ok(Json(json!({ "ok": true, "id": body.id })))
}

async fn get_document(
    State(state): State<AppState>,
    Path((collection, id)): Path<(String, String)>,
) -> Result<Json<Value>, AppError> {
    let db = state.db.lock();
    let doc = db.get_document(&collection, &id)?;
    Ok(Json(json!(doc)))
}

async fn update_document(
    State(state): State<AppState>,
    Path((collection, id)): Path<(String, String)>,
    Json(data): Json<Value>,
) -> Result<Json<Value>, AppError> {
    let db = state.db.lock();
    let doc = Document {
        id: id.clone(),
        data,
    };
    db.upsert_document(&collection, doc)?;
    Ok(Json(json!({ "ok": true, "id": id })))
}

async fn delete_document(
    State(state): State<AppState>,
    Path((collection, id)): Path<(String, String)>,
) -> Result<Json<Value>, AppError> {
    let db = state.db.lock();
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
    State(state): State<AppState>,
    Path(collection): Path<String>,
    Json(body): Json<ImportBody>,
) -> Result<Json<Value>, AppError> {
    let db = state.db.lock();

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

// Embeddings (Semantic Search)
#[derive(Deserialize)]
struct StoreEmbeddingBody {
    /// Raw embedding vector (BYOE - Bring Your Own Embeddings)
    embedding: Option<Vec<f32>>,
    /// Text to generate embedding from (requires OPENAI_API_KEY)
    text: Option<String>,
    /// Model name for tracking (used with raw embeddings)
    model_name: Option<String>,
}

async fn store_embedding(
    State(state): State<AppState>,
    Path((collection, id)): Path<(String, String)>,
    Json(body): Json<StoreEmbeddingBody>,
) -> Result<Json<Value>, AppError> {
    // Determine the embedding: either provided directly or generated from text
    let (embedding, model_name) = match (body.embedding, body.text) {
        // BYOE: Use provided embedding
        (Some(emb), None) => (emb, body.model_name),

        // Generate embedding from text
        (None, Some(text)) => {
            let service = state.embeddings.as_ref().ok_or_else(|| {
                AppError(branedb_core::Error::InvalidOperation(
                    "Embedding service not configured. Set OPENAI_API_KEY to enable text-to-embedding generation, or provide a raw embedding vector.".into()
                ))
            })?;

            let result = service
                .embed(&text, embeddings::EmbedKind::Document)
                .await
                .map_err(|e| {
                    AppError(branedb_core::Error::InvalidOperation(format!(
                        "Failed to generate embedding: {}",
                        e
                    )))
                })?;

            (result.embedding, Some(result.model))
        }

        // Both provided - use raw embedding, ignore text
        (Some(emb), Some(_)) => (emb, body.model_name),

        // Neither provided - error
        (None, None) => {
            return Err(AppError(branedb_core::Error::InvalidOperation(
                "Either 'embedding' (raw vector) or 'text' (to generate embedding) must be provided".into()
            )));
        }
    };

    let dimensions = embedding.len();
    let db = state.db.lock();
    db.store_embedding_with_model(&collection, &id, &embedding, model_name.as_deref())?;

    Ok(Json(json!({
        "ok": true,
        "id": id,
        "dimensions": dimensions,
        "model": model_name
    })))
}

async fn get_embedding(
    State(state): State<AppState>,
    Path((collection, id)): Path<(String, String)>,
) -> Result<Json<Value>, AppError> {
    let db = state.db.lock();
    let result = db.get_embedding(&collection, &id)?;
    match result {
        Some(embedding) => {
            let dimensions = embedding.len();
            Ok(Json(json!({
                "id": id,
                "embedding": embedding,
                "dimensions": dimensions
            })))
        }
        None => Err(AppError(branedb_core::Error::NotFound(format!(
            "Embedding not found for '{}'",
            id
        )))),
    }
}

async fn delete_embedding(
    State(state): State<AppState>,
    Path((collection, id)): Path<(String, String)>,
) -> Result<Json<Value>, AppError> {
    let db = state.db.lock();
    db.delete_embedding(&collection, &id)?;
    Ok(Json(json!({ "ok": true })))
}

#[derive(Deserialize)]
struct SemanticSearchBody {
    /// Pre-computed query vector (BYOE). Optional if `query` text is provided.
    embedding: Option<Vec<f32>>,
    /// Query text — embedded server-side (query-kind) using the configured
    /// embedding service. Ensures the query shares the stored vectors' space.
    query: Option<String>,
    k: Option<usize>,
    filter_by: Option<String>,
}

async fn semantic_search(
    State(state): State<AppState>,
    Path(collection): Path<String>,
    Extension(auth): Extension<AdminAuth>,
    Json(body): Json<SemanticSearchBody>,
) -> Result<Json<Value>, AppError> {
    // Resolve the query vector: provided directly, or embedded from `query` text
    // using the same service/model that stored the vectors.
    let query_vec: Vec<f32> = match (body.embedding, body.query) {
        (Some(v), _) => v,
        (None, Some(text)) => {
            let service = state.embeddings.as_ref().ok_or_else(|| {
                AppError(branedb_core::Error::InvalidOperation(
                    "Semantic search needs an embedding service (set BRANEDB_EMBED_BASE_URL, \
                     e.g. http://localhost:11434/v1 for Ollama, or an API key), or pass a raw \
                     'embedding' vector."
                        .into(),
                ))
            })?;
            service
                .embed(&text, embeddings::EmbedKind::Query)
                .await
                .map_err(|e| {
                    AppError(branedb_core::Error::InvalidOperation(format!(
                        "Failed to embed query: {}",
                        e
                    )))
                })?
                .embedding
        }
        (None, None) => {
            return Err(AppError(branedb_core::Error::InvalidOperation(
                "Provide either 'query' (text) or 'embedding' (raw vector)".into(),
            )));
        }
    };

    let db = state.db.lock();
    let start = std::time::Instant::now();

    let k = body.k.unwrap_or(10);
    let filter = auth.apply_filter(body.filter_by);
    let results = db.search_semantic(&collection, &query_vec, k, filter.as_deref())?;

    let search_time_ms = start.elapsed().as_millis() as u64;

    // Fetch documents for each result
    let mut hits = Vec::new();
    for (id, score) in results {
        let doc = db.get_document(&collection, &id).ok();
        hits.push(json!({
            "id": id,
            "score": score,
            "document": doc.map(|d| d.data)
        }));
    }

    Ok(Json(json!({
        "hits": hits,
        "search_time_ms": search_time_ms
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
    State(state): State<AppState>,
    Path(collection): Path<String>,
    Query(query): Query<SearchQuery>,
    Extension(auth): Extension<AdminAuth>,
) -> Result<Json<Value>, AppError> {
    let db = state.db.lock();

    let page = query.page.unwrap_or(1);
    let limit = query.limit.unwrap_or(20);
    let offset = (page - 1) * limit;

    let options = SearchOptions {
        query_by: query
            .query_by
            .map(|s| s.split(',').map(|s| s.trim().to_string()).collect())
            .unwrap_or_default(),
        filter_by: auth.apply_filter(query.filter_by),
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
    State(state): State<AppState>,
    Path(collection): Path<String>,
    Json(body): Json<ExpandBody>,
) -> Result<Json<Value>, AppError> {
    let db = state.db.lock();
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
    State(state): State<AppState>,
    Path(collection): Path<String>,
    Json(body): Json<TraverseBody>,
) -> Result<Json<Value>, AppError> {
    let db = state.db.lock();
    let result = db.traverse(&collection, &body.seeds, &body.pattern, body.max_results)?;
    Ok(Json(json!(result)))
}

#[derive(Deserialize)]
struct PagerankBody {
    damping: Option<f64>,
    iterations: Option<u32>,
}

async fn compute_pagerank(
    State(state): State<AppState>,
    Path(collection): Path<String>,
    Json(body): Json<PagerankBody>,
) -> Result<Json<Value>, AppError> {
    let db = state.db.lock();
    db.compute_pagerank(&collection, body.damping, body.iterations)?;
    Ok(Json(json!({ "ok": true })))
}

#[derive(Deserialize)]
struct PagerankQuery {
    limit: Option<usize>,
}

async fn get_top_pagerank(
    State(state): State<AppState>,
    Path(collection): Path<String>,
    Query(query): Query<PagerankQuery>,
) -> Result<Json<Value>, AppError> {
    let db = state.db.lock();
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
    State(state): State<AppState>,
    Path(collection): Path<String>,
    Query(query): Query<FacetQuery>,
) -> Result<Json<Value>, AppError> {
    let db = state.db.lock();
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
    State(state): State<AppState>,
    Path(collection): Path<String>,
) -> Result<Json<Value>, AppError> {
    let db = state.db.lock();
    db.enable_temporal(&collection)?;
    Ok(Json(
        json!({ "ok": true, "message": "Temporal features enabled" }),
    ))
}

// Disable temporal features
async fn disable_temporal(
    State(state): State<AppState>,
    Path(collection): Path<String>,
) -> Result<Json<Value>, AppError> {
    let db = state.db.lock();
    db.disable_temporal(&collection)?;
    Ok(Json(
        json!({ "ok": true, "message": "Temporal features disabled" }),
    ))
}

// Check temporal status
async fn get_temporal_status(
    State(state): State<AppState>,
    Path(collection): Path<String>,
) -> Result<Json<Value>, AppError> {
    let db = state.db.lock();
    let enabled = db.has_temporal(&collection)?;
    Ok(Json(json!({ "enabled": enabled })))
}

// Commit a new snapshot
#[derive(Deserialize)]
struct CommitSnapshotBody {
    name: Option<String>,
    description: Option<String>,
    metadata: Option<Value>,
    /// User-specified timestamp for when the data was effective/valid (Unix timestamp)
    effective_at: Option<i64>,
}

async fn commit_snapshot(
    State(state): State<AppState>,
    Path(collection): Path<String>,
    Json(body): Json<CommitSnapshotBody>,
) -> Result<Json<Value>, AppError> {
    let db = state.db.lock();
    let options = CommitSnapshotOptions {
        name: body.name,
        description: body.description,
        metadata: body.metadata,
        effective_at: body.effective_at,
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
    State(state): State<AppState>,
    Path(collection): Path<String>,
    Query(query): Query<ListSnapshotsQuery>,
) -> Result<Json<Value>, AppError> {
    let db = state.db.lock();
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
    State(state): State<AppState>,
    Path((collection, snapshot_id)): Path<(String, String)>,
) -> Result<Json<Value>, AppError> {
    let db = state.db.lock();
    let snapshot = db.get_snapshot(&collection, &snapshot_id)?;
    Ok(Json(json!(snapshot)))
}

// Get snapshot at time
#[derive(Deserialize)]
struct AtTimeQuery {
    timestamp: i64,
}

async fn get_snapshot_at_time(
    State(state): State<AppState>,
    Path(collection): Path<String>,
    Query(query): Query<AtTimeQuery>,
) -> Result<Json<Value>, AppError> {
    let db = state.db.lock();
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
    State(state): State<AppState>,
    Path((collection, snapshot_id)): Path<(String, String)>,
    Query(query): Query<PaginationQuery>,
) -> Result<Json<Value>, AppError> {
    let db = state.db.lock();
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
    State(state): State<AppState>,
    Path((collection, snapshot_id, doc_id)): Path<(String, String, String)>,
) -> Result<Json<Value>, AppError> {
    let db = state.db.lock();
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
    State(state): State<AppState>,
    Path((collection, snapshot_id)): Path<(String, String)>,
    Query(query): Query<SearchQuery>,
) -> Result<Json<Value>, AppError> {
    let db = state.db.lock();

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
    State(state): State<AppState>,
    Path((collection, snapshot_id)): Path<(String, String)>,
    Json(body): Json<ExpandBody>,
) -> Result<Json<Value>, AppError> {
    let db = state.db.lock();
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
    State(state): State<AppState>,
    Path((collection, from_snapshot, to_snapshot)): Path<(String, String, String)>,
) -> Result<Json<Value>, AppError> {
    let db = state.db.lock();
    let delta = db.get_delta(&collection, &from_snapshot, &to_snapshot)?;
    Ok(Json(json!(delta)))
}

// Get timeline for a document
#[derive(Deserialize)]
struct TimelineQuery {
    include_data: Option<bool>,
}

async fn get_timeline(
    State(state): State<AppState>,
    Path((collection, doc_id)): Path<(String, String)>,
    Query(query): Query<TimelineQuery>,
) -> Result<Json<Value>, AppError> {
    let db = state.db.lock();
    let timeline = db.get_timeline(&collection, &doc_id, query.include_data.unwrap_or(false))?;
    Ok(Json(json!(timeline)))
}

// Get ghost nodes
#[derive(Deserialize)]
struct GhostQuery {
    seeds: Option<String>,
}

async fn get_ghost_nodes(
    State(state): State<AppState>,
    Path(collection): Path<String>,
    Query(query): Query<GhostQuery>,
) -> Result<Json<Value>, AppError> {
    let db = state.db.lock();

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
    State(state): State<AppState>,
    Path(collection): Path<String>,
    Json(body): Json<ExpandWithHistoryBody>,
) -> Result<Json<Value>, AppError> {
    let db = state.db.lock();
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
    State(state): State<AppState>,
    Path((collection, snapshot_id)): Path<(String, String)>,
    Json(body): Json<SetReportBody>,
) -> Result<Json<Value>, AppError> {
    let db = state.db.lock();
    db.set_snapshot_report(&collection, &snapshot_id, &body.report_type, &body.content)?;
    Ok(Json(json!({ "ok": true })))
}

async fn get_snapshot_report(
    State(state): State<AppState>,
    Path((collection, snapshot_id, report_type)): Path<(String, String, String)>,
) -> Result<Json<Value>, AppError> {
    let db = state.db.lock();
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
    State(state): State<AppState>,
    Path((collection, snapshot_id)): Path<(String, String)>,
) -> Result<Json<Value>, AppError> {
    let db = state.db.lock();
    let reports = db.list_snapshot_reports(&collection, &snapshot_id)?;
    Ok(Json(json!(reports)))
}

// Delta reports
async fn set_delta_report(
    State(state): State<AppState>,
    Path((collection, from_snapshot, to_snapshot)): Path<(String, String, String)>,
    Json(body): Json<SetReportBody>,
) -> Result<Json<Value>, AppError> {
    let db = state.db.lock();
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
    State(state): State<AppState>,
    Path((collection, from_snapshot, to_snapshot, report_type)): Path<(
        String,
        String,
        String,
        String,
    )>,
) -> Result<Json<Value>, AppError> {
    let db = state.db.lock();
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
    State(state): State<AppState>,
    Path((collection, from_snapshot, to_snapshot)): Path<(String, String, String)>,
) -> Result<Json<Value>, AppError> {
    let db = state.db.lock();
    let reports = db.list_delta_reports(&collection, &from_snapshot, &to_snapshot)?;
    Ok(Json(json!(reports)))
}

// ===== Report generation (LLM surface over memory) =====

fn require_generation(state: &AppState) -> Result<&GenerationService, AppError> {
    state.generation.as_ref().ok_or_else(|| {
        AppError(branedb_core::Error::InvalidOperation(
            "Generation service not configured. Set BRANEDB_GEN_BASE_URL (e.g. \
             http://localhost:11434/v1 for Ollama) or an API key to enable reports."
                .into(),
        ))
    })
}

/// Generate + store a delta (session) report between two snapshots.
async fn generate_delta_report_handler(
    State(state): State<AppState>,
    Path((collection, from_snapshot, to_snapshot)): Path<(String, String, String)>,
) -> Result<Json<Value>, AppError> {
    let gen = require_generation(&state)?.clone();
    let summary =
        reports::generate_delta_report(&state.db, &gen, &collection, &from_snapshot, &to_snapshot)
            .await
            .map_err(|e| AppError(branedb_core::Error::InvalidOperation(e)))?;
    Ok(Json(reports::report_response(
        &summary,
        "delta",
        json!({ "from": from_snapshot, "to": to_snapshot }),
    )))
}

#[derive(Deserialize)]
struct TopicReportBody {
    /// The topic/tag to consolidate (e.g. "auth").
    topic: String,
}

/// Generate + store a community (topic) report for a tag at a snapshot.
async fn generate_topic_report_handler(
    State(state): State<AppState>,
    Path((collection, snapshot_id)): Path<(String, String)>,
    Json(body): Json<TopicReportBody>,
) -> Result<Json<Value>, AppError> {
    let gen = require_generation(&state)?.clone();

    // Gather memories linked to the topic/tag node. Edges are auto-extracted from
    // the `tags` array (stored memory -> tag), so a 1-hop bidirectional expansion
    // from the tag node surfaces its memories.
    let memories: Vec<String> = {
        let db = state.db.lock();
        let opts = ExpandOptions {
            depth: 1,
            edge_types: None,
            max_nodes: Some(200),
        };
        match db.expand(&collection, std::slice::from_ref(&body.topic), opts) {
            Ok(subgraph) => subgraph
                .nodes
                .into_iter()
                .filter(|n| n.id != body.topic) // exclude the tag node itself
                .filter_map(|n| {
                    n.document
                        .as_ref()
                        .and_then(|d| d.get("content"))
                        .and_then(|c| c.as_str())
                        .map(|s| s.to_string())
                })
                .collect(),
            Err(_) => Vec::new(),
        }
    };

    let summary = reports::generate_community_report(
        &state.db,
        &gen,
        &collection,
        &snapshot_id,
        &body.topic,
        &memories,
    )
    .await
    .map_err(|e| AppError(branedb_core::Error::InvalidOperation(e)))?;

    Ok(Json(reports::report_response(
        &summary,
        "community",
        json!({ "topic": body.topic, "memory_count": memories.len() }),
    )))
}

#[cfg(test)]
mod tests {
    use super::is_loopback_bind;

    #[test]
    fn loopback_addresses_are_localhost_only() {
        assert!(is_loopback_bind("127.0.0.1"));
        assert!(is_loopback_bind("127.0.0.53")); // anywhere in 127.0.0.0/8
        assert!(is_loopback_bind("localhost"));
        assert!(is_loopback_bind("LOCALHOST")); // case-insensitive alias
        assert!(is_loopback_bind("::1")); // IPv6 loopback
    }

    #[test]
    fn non_loopback_addresses_are_network_exposed() {
        assert!(!is_loopback_bind("0.0.0.0"));
        assert!(!is_loopback_bind("::"));
        assert!(!is_loopback_bind("192.168.1.10"));
        assert!(!is_loopback_bind("10.0.0.1"));
        assert!(!is_loopback_bind("not-an-address"));
    }
}
