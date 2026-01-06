//! Tool definitions for LLM function calling

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

/// A tool that the LLM can call
#[derive(Debug, Clone, Serialize)]
pub struct Tool {
    pub name: String,
    pub description: String,
    pub parameters: Value,
}

/// A tool call from the LLM
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolCall {
    pub id: String,
    pub name: String,
    pub args: Value,
}

/// Result of executing a tool
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolResult {
    pub id: String,
    pub name: String,
    pub result: Value,
}

/// Get the tools available for BraneDB chat
pub fn get_tools() -> Vec<Tool> {
    vec![
        Tool {
            name: "search_documents".to_string(),
            description: "Search for documents in the database using full-text search. Results will be displayed in the graph visualizer across all snapshots in the timeline.".to_string(),
            parameters: json!({
                "type": "object",
                "properties": {
                    "query": {
                        "type": "string",
                        "description": "Search query - can be keywords, phrases, or document IDs"
                    },
                    "type_filter": {
                        "type": "string",
                        "description": "Optional: filter results to a specific document type"
                    }
                },
                "required": ["query"]
            }),
        },
        Tool {
            name: "get_document".to_string(),
            description: "Get the full content of a specific document by ID".to_string(),
            parameters: json!({
                "type": "object",
                "properties": {
                    "id": {
                        "type": "string",
                        "description": "The document ID to retrieve"
                    }
                },
                "required": ["id"]
            }),
        },
        Tool {
            name: "expand_graph".to_string(),
            description: "Expand the graph from seed nodes to find connected documents. Results will be displayed in the visualizer.".to_string(),
            parameters: json!({
                "type": "object",
                "properties": {
                    "seeds": {
                        "type": "array",
                        "items": { "type": "string" },
                        "description": "Document IDs to expand from"
                    },
                    "depth": {
                        "type": "integer",
                        "description": "How many hops to traverse (1-3 recommended)",
                        "default": 1
                    }
                },
                "required": ["seeds"]
            }),
        },
    ]
}

/// Convert tools to Gemini's function declaration format
pub fn tools_to_gemini_format() -> Value {
    let tools = get_tools();
    let declarations: Vec<Value> = tools
        .into_iter()
        .map(|t| {
            json!({
                "name": t.name,
                "description": t.description,
                "parameters": t.parameters
            })
        })
        .collect();

    json!({
        "function_declarations": declarations
    })
}
