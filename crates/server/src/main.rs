use axum::{
    extract::{Path, Query, State},
    http::{header, Method, StatusCode},
    middleware,
    response::Json,
    routing::{get, post},
    Router,
};
use branedb_core::{
    Brane, BraneBuilder, BulkImportOptions, CollectionSchema, CommitSnapshotOptions, Document,
    Error as BraneError, ExpandOptions, ExpandWithHistoryOptions, LicenseManager, SearchOptions,
};
use inquire::{Password, PasswordDisplayMode, Text};
use parking_lot::Mutex;
use std::io::{self, Write};
use serde::Deserialize;
use serde_json::{json, Value};
use std::net::SocketAddr;
use std::sync::Arc;
use tower_http::cors::{AllowOrigin, CorsLayer};

mod admin;
mod auth;
mod csrf;
mod embeddings;
mod llm;
mod rate_limit;

use auth::AuthState;
use csrf::csrf_protection_layer;
use embeddings::EmbeddingService;
use llm::LlmConfig;
use rate_limit::{RateLimitConfig, RateLimitState};

/// Shared application state
#[derive(Clone)]
pub struct AppState {
    pub db: Arc<Mutex<Brane>>,
    pub auth: AuthState,
    pub llm: LlmConfig,
    pub embeddings: Option<EmbeddingService>,
}

/// Interactive registration flow
fn interactive_register(license_manager: &mut LicenseManager) -> Option<()> {
    println!("\n─── Register New Account ───\n");

    // Get email
    let email = match Text::new("Email:").prompt() {
        Ok(e) => e,
        Err(_) => {
            println!("✗ Failed to read email.");
            return None;
        }
    };

    if email.is_empty() || !email.contains('@') {
        println!("✗ Invalid email address.");
        return None;
    }

    // Get password with confirmation
    let password = match Password::new("Password (min 8 chars):")
        .with_display_mode(PasswordDisplayMode::Masked)
        .with_custom_confirmation_message("Confirm password:")
        .with_custom_confirmation_error_message("Passwords don't match")
        .prompt()
    {
        Ok(p) => p,
        Err(_) => {
            println!("✗ Failed to read password.");
            return None;
        }
    };

    if password.len() < 8 {
        println!("✗ Password must be at least 8 characters.");
        return None;
    }

    println!("\nRegistering...");

    match license_manager.register(&email, &password, "free") {
        Ok(response) => {
            println!("✓ Account created! Tier: {}", response.tier);
            if !response.email_verified {
                println!("\n⚠ Please check your email to verify your account.");
                println!("  You have 7 days to verify before access is restricted.");
            }
            Some(())
        }
        Err(e) => {
            println!("✗ Registration failed: {}", e);
            None
        }
    }
}

/// Interactive login flow
fn interactive_login(license_manager: &mut LicenseManager) -> Option<()> {
    println!("\n─── Login to Existing Account ───\n");

    // Get email
    let email = match Text::new("Email:").prompt() {
        Ok(e) => e,
        Err(_) => {
            println!("✗ Failed to read email.");
            return None;
        }
    };

    if email.is_empty() {
        println!("✗ Email cannot be empty.");
        return None;
    }

    // Get password
    let password = match Password::new("Password:")
        .with_display_mode(PasswordDisplayMode::Masked)
        .without_confirmation()
        .prompt()
    {
        Ok(p) => p,
        Err(_) => {
            println!("✗ Failed to read password.");
            return None;
        }
    };

    if password.is_empty() {
        println!("✗ Password cannot be empty.");
        return None;
    }

    println!("\nLogging in...");

    match license_manager.login(&email, &password) {
        Ok(response) => {
            println!("✓ Logged in! Tier: {}", response.tier);
            if response.limits.max_documents < 0 {
                println!("  Limits: Unlimited");
            } else {
                println!(
                    "  Limits: {} documents, {} edges",
                    response.limits.max_documents, response.limits.max_edges
                );
            }
            Some(())
        }
        Err(e) => {
            println!("✗ Login failed: {}", e);
            None
        }
    }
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

    // Check if binding to localhost only
    let bind_addr = std::env::var("BRANEDB_BIND")
        .unwrap_or_else(|_| "0.0.0.0".to_string());
    let localhost_only = bind_addr == "127.0.0.1" || bind_addr == "localhost";

    // Check if license validation should be skipped (for development)
    let skip_license = std::env::var("BRANEDB_SKIP_LICENSE")
        .map(|v| v == "true" || v == "1")
        .unwrap_or(false);

    // Check for existing credentials or run interactive registration
    if !skip_license {
        let mut license_manager = LicenseManager::default();
        if !license_manager.has_credentials() && std::env::var("BRANEDB_API_KEY").is_err() {
            // No credentials found - run interactive registration
            println!("\n╔══════════════════════════════════════════════════════════════════╗");
            println!("║                    BraneDB License Setup                         ║");
            println!("╠══════════════════════════════════════════════════════════════════╣");
            println!("║  No license credentials found.                                   ║");
            println!("║                                                                  ║");
            println!("║  Options:                                                        ║");
            println!("║    1. Register a new account (free tier included)                ║");
            println!("║    2. Login with existing account                                ║");
            println!("║    3. Continue without license (limited to 25 docs, 300 edges)   ║");
            println!("║    4. Skip license (set BRANEDB_SKIP_LICENSE=true)               ║");
            println!("╚══════════════════════════════════════════════════════════════════╝\n");

            loop {
                print!("Choose an option [1/2/3]: ");
                io::stdout().flush().unwrap();

                let mut choice = String::new();
                io::stdin().read_line(&mut choice).unwrap();
                let choice = choice.trim();

                match choice {
                    "1" => {
                        // Register new account
                        if let Some(_) = interactive_register(&mut license_manager) {
                            println!("\n✓ Registration successful! Credentials saved.\n");
                            break;
                        }
                    }
                    "2" => {
                        // Login to existing account
                        if let Some(_) = interactive_login(&mut license_manager) {
                            println!("\n✓ Login successful! Credentials saved.\n");
                            break;
                        }
                    }
                    "3" => {
                        println!("\nContinuing with free tier limits (100 documents, 500 edges).\n");
                        break;
                    }
                    _ => {
                        println!("Invalid option. Please enter 1, 2, or 3.");
                    }
                }
            }
        }
    }

    println!("Opening database: {}", db_path);

    // Build database with license handling
    let mut builder = BraneBuilder::new().path(db_path);
    if skip_license {
        builder = builder.skip_license();
        println!("License validation: Skipped (BRANEDB_SKIP_LICENSE=true)");
    }

    let mut db = builder.build().expect("Failed to open database");

    // Sync usage to backend on startup
    let (doc_count, edge_count) = db.get_usage();
    if doc_count > 0 || edge_count > 0 {
        if let Err(e) = db.sync_usage() {
            eprintln!("Warning: Failed to sync usage on startup: {}", e);
        }
    }

    // Display license info
    let tier = db.license_tier();
    let limits = db.license_limits();

    if tier == "unknown" || tier == "free" {
        println!("\n╔══════════════════════════════════════════════════════════════════╗");
        println!("║                    BraneDB License Notice                        ║");
        println!("╠══════════════════════════════════════════════════════════════════╣");
        if tier == "unknown" && !skip_license {
            println!("║  No license configured. Running with FREE tier limits.          ║");
            println!("║                                                                  ║");
            println!("║  FREE tier limits:                                               ║");
            println!("║    • {} documents                                               ║", limits.max_documents);
            println!("║    • {} edges                                                  ║", limits.max_edges);
            println!("║                                                                  ║");
            println!("║  To register or upgrade:                                         ║");
            println!("║    1. Visit https://branedb.com/register                         ║");
            println!("║    2. Set BRANEDB_API_KEY environment variable                   ║");
            println!("║                                                                  ║");
            println!("║  For development without limits:                                 ║");
            println!("║    Set BRANEDB_SKIP_LICENSE=true                                 ║");
        } else if tier == "free" {
            println!("║  License: FREE tier                                              ║");
            println!("║  Limits: {} documents, {} edges                            ║", limits.max_documents, limits.max_edges);
            println!("║                                                                  ║");
            println!("║  Upgrade at https://branedb.com/pricing                          ║");
        } else {
            println!("║  License validation skipped (development mode)                   ║");
            println!("║  Using FREE tier limits: {} docs, {} edges                 ║", limits.max_documents, limits.max_edges);
        }
        println!("╚══════════════════════════════════════════════════════════════════╝\n");
    } else {
        println!("License: {} tier", tier.to_uppercase());
        if limits.max_documents < 0 {
            println!("Limits: Unlimited");
        } else {
            println!("Limits: {} documents, {} edges", limits.max_documents, limits.max_edges);
        }
    }

    // Create app state
    let auth_state = AuthState::new(admin_token.clone(), localhost_only);
    let llm_config = LlmConfig::from_env();
    if llm_config.is_ready() {
        println!("LLM chat enabled with provider: {:?}, model: {}", llm_config.provider, llm_config.model);
    } else {
        println!("LLM chat disabled (set BRANEDB_GEMINI_API_KEY to enable)");
    }

    // Initialize embedding service if OPENAI_API_KEY is set
    let embedding_service = EmbeddingService::try_from_env();
    if let Some(ref svc) = embedding_service {
        println!("Embedding service enabled with model: {}", svc.model());
    } else {
        println!("Embedding service disabled (set OPENAI_API_KEY to enable server-side embeddings)");
    }

    let state = AppState {
        db: Arc::new(Mutex::new(db)),
        auth: auth_state.clone(),
        llm: llm_config,
        embeddings: embedding_service,
    };

    // Build API routes
    let api_routes = Router::new()
        // Health & License
        .route("/health", get(health))
        .route("/license", get(get_license_info))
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
        .route("/collections/:collection/documents", get(list_documents).post(create_document))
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
        );

    // Build full app with optional admin UI
    let mut app = api_routes;

    if admin_ui_enabled {
        app = app.nest("/admin", admin::router());
        println!("Admin UI enabled at /admin");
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
                .allow_methods([Method::GET, Method::POST, Method::PUT, Method::PATCH, Method::DELETE])
                .allow_headers([header::CONTENT_TYPE, header::AUTHORIZATION, header::HeaderName::from_static("x-branedb-api-key")])
        }
    } else if localhost_only {
        // Permissive for localhost-only development
        CorsLayer::permissive()
    } else {
        // Restrictive by default for network-accessible servers
        CorsLayer::new()
            .allow_methods([Method::GET, Method::POST, Method::PUT, Method::PATCH, Method::DELETE])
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
        .layer(middleware::from_fn_with_state(
            auth_state,
            auth::auth_layer,
        ))
        .layer(middleware::from_fn_with_state(
            rate_limit_state,
            rate_limit::rate_limit_layer,
        ))
        .layer(cors_layer)
        .with_state(state);

    let addr = format!("{}:{}", bind_addr, port);
    println!("BraneDB server listening on http://{}", addr);

    // Security warnings
    if !localhost_only && admin_token.is_none() {
        eprintln!("\n⚠️  SECURITY WARNING: Server is accessible on the network without authentication!");
        eprintln!("   Set BRANEDB_ADMIN_TOKEN environment variable to require authentication.");
        eprintln!("   Or set BRANEDB_BIND=127.0.0.1 to bind to localhost only.\n");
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
            BraneError::InvalidSchema(msg) => (StatusCode::BAD_REQUEST, "INVALID_SCHEMA", msg.clone()),
            // License errors - 402 Payment Required for limits, 403 for other license issues
            BraneError::DocumentLimitExceeded { current, max } => (
                StatusCode::PAYMENT_REQUIRED,
                "DOCUMENT_LIMIT_EXCEEDED",
                format!("Document limit exceeded: {}/{} documents. Upgrade at https://branedb.com/pricing", current, max),
            ),
            BraneError::EdgeLimitExceeded { current, max } => (
                StatusCode::PAYMENT_REQUIRED,
                "EDGE_LIMIT_EXCEEDED",
                format!("Edge limit exceeded: {}/{} edges. Upgrade at https://branedb.com/pricing", current, max),
            ),
            BraneError::RegistrationRequired(msg) => (
                StatusCode::PAYMENT_REQUIRED,
                "REGISTRATION_REQUIRED",
                msg.clone(),
            ),
            BraneError::LicenseValidation(msg) => (
                StatusCode::FORBIDDEN,
                "LICENSE_VALIDATION_FAILED",
                msg.clone(),
            ),
            BraneError::EmailVerificationRequired(msg) => (
                StatusCode::FORBIDDEN,
                "EMAIL_VERIFICATION_REQUIRED",
                msg.clone(),
            ),
            BraneError::LicenseExpired(msg) => (
                StatusCode::PAYMENT_REQUIRED,
                "LICENSE_EXPIRED",
                msg.clone(),
            ),
            _ => (StatusCode::INTERNAL_SERVER_ERROR, "INTERNAL_ERROR", self.0.to_string()),
        };
        (status, Json(json!({ "error": true, "code": code, "message": message }))).into_response()
    }
}

// Health
async fn health() -> Json<Value> {
    Json(json!({ "ok": true, "version": env!("CARGO_PKG_VERSION") }))
}

// License info
async fn get_license_info(State(state): State<AppState>) -> Json<Value> {
    let db = state.db.lock();
    let tier = db.license_tier();
    let limits = db.license_limits();

    Json(json!({
        "tier": tier,
        "limits": {
            "max_documents": limits.max_documents,
            "max_edges": limits.max_edges,
            "unlimited": limits.max_documents < 0
        },
        "upgrade_url": "https://branedb.com/pricing"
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
    let mut db = state.db.lock();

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

    // Sync usage to backend after bulk operations (best-effort)
    let _ = db.sync_usage();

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
    /// Model to use for generation (used with text, default: text-embedding-3-small)
    model: Option<String>,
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

            let result = service.embed(&text).await.map_err(|e| {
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
    embedding: Vec<f32>,
    k: Option<usize>,
    filter_by: Option<String>,
}

async fn semantic_search(
    State(state): State<AppState>,
    Path(collection): Path<String>,
    Json(body): Json<SemanticSearchBody>,
) -> Result<Json<Value>, AppError> {
    let db = state.db.lock();
    let start = std::time::Instant::now();

    let k = body.k.unwrap_or(10);
    let results = db.search_semantic(&collection, &body.embedding, k, body.filter_by.as_deref())?;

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
