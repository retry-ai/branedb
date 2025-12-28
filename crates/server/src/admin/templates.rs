//! Askama templates for the admin UI

use askama::Template;
use serde::Serialize;

/// Base context available to all templates
#[derive(Clone)]
pub struct BaseContext {
    pub version: &'static str,
}

impl Default for BaseContext {
    fn default() -> Self {
        Self {
            version: env!("CARGO_PKG_VERSION"),
        }
    }
}

/// Collection summary for listing
#[derive(Clone, Serialize)]
pub struct CollectionInfo {
    pub name: String,
    pub document_count: usize,
    pub has_temporal: bool,
    pub snapshot_count: usize,
}

/// Document summary for listing
#[derive(Clone, Serialize)]
pub struct DocumentSummary {
    pub id: String,
    pub label: String,
    pub doc_type: String,
}

/// Dashboard page
#[derive(Template)]
#[template(path = "dashboard.html")]
pub struct DashboardTemplate {
    pub base: BaseContext,
    pub collections: Vec<CollectionInfo>,
    pub total_documents: usize,
    pub temporal_count: usize,
}

/// Collections list page
#[derive(Template)]
#[template(path = "collections.html")]
pub struct CollectionsTemplate {
    pub base: BaseContext,
    pub collections: Vec<CollectionInfo>,
}

/// Collection detail page
#[derive(Template)]
#[template(path = "collection_detail.html")]
pub struct CollectionDetailTemplate {
    pub base: BaseContext,
    pub collection: CollectionInfo,
    pub documents: Vec<DocumentSummary>,
    pub page: usize,
    pub total_pages: usize,
}

/// Visualizer page
#[derive(Template)]
#[template(path = "visualizer.html")]
pub struct VisualizerTemplate {
    pub base: BaseContext,
    pub collections: Vec<String>,
    pub current_collection: String,
    pub current_collection_value: String,
}

/// Token management page
#[derive(Template)]
#[template(path = "tokens.html")]
pub struct TokensTemplate {
    pub base: BaseContext,
    pub tokens: Vec<TokenDisplay>,
}

/// Token display info
#[derive(Clone, Serialize)]
pub struct TokenDisplay {
    pub id: String,
    pub prefix: String,
    pub description: String,
    pub collections: String,
    pub operations: String,
    pub expires_at: Option<String>,
    pub created_at: String,
    pub last_used_at: Option<String>,
}

// === HTMX Partials ===

/// Document list partial (for HTMX updates)
#[derive(Template)]
#[template(path = "partials/document_list.html")]
pub struct DocumentListPartial {
    pub documents: Vec<DocumentSummary>,
    pub collection: String,
}

/// Document detail partial
#[derive(Template)]
#[template(path = "partials/document_detail.html")]
pub struct DocumentDetailPartial {
    pub id: String,
    pub doc_type: String,
    pub json: String,
    pub collection: String,
}

/// Search results partial
#[derive(Template)]
#[template(path = "partials/search_results.html")]
pub struct SearchResultsPartial {
    pub documents: Vec<DocumentSummary>,
    pub collection: String,
    pub query: String,
    pub found: usize,
}

/// Graph data partial (JSON for visualizer)
#[derive(Template)]
#[template(path = "partials/graph_data.html")]
pub struct GraphDataPartial {
    pub nodes_json: String,
    pub edges_json: String,
}

/// Token row partial (for after creation)
#[derive(Template)]
#[template(path = "partials/token_row.html")]
pub struct TokenRowPartial {
    pub token: TokenDisplay,
    pub secret: Option<String>,
}
