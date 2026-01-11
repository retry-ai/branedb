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
            description: "PREFERRED: Search for documents using full-text search. Use this first to find documents. Results show in the graph across all snapshots. Returns document data AND timeline of snapshots with effective dates (use to answer 'when was X registered' questions).".to_string(),
            parameters: json!({
                "type": "object",
                "properties": {
                    "query": {
                        "type": "string",
                        "description": "Search query - domain names, company names, keywords, etc."
                    },
                    "type_filter": {
                        "type": "string",
                        "description": "Optional: filter to type (domain, company, subdomain, nameserver, dns_record)"
                    }
                },
                "required": ["query"]
            }),
        },
        Tool {
            name: "get_document".to_string(),
            description: "Get full document by ID. Only use if you know the exact ID from a previous search. IDs are formatted as 'type:name' (e.g., 'domain:example.fi'). If unsure, use search_documents first.".to_string(),
            parameters: json!({
                "type": "object",
                "properties": {
                    "id": {
                        "type": "string",
                        "description": "Document ID - can be just the name (e.g., 'example.fi') or full ID (e.g., 'domain:example.fi')"
                    }
                },
                "required": ["id"]
            }),
        },
        Tool {
            name: "get_documents".to_string(),
            description: "Get multiple documents by ID in one call. More efficient than multiple get_document calls. Use when you need details for several documents from search results.".to_string(),
            parameters: json!({
                "type": "object",
                "properties": {
                    "ids": {
                        "type": "array",
                        "items": { "type": "string" },
                        "description": "Array of document IDs to fetch (max 20)"
                    }
                },
                "required": ["ids"]
            }),
        },
        Tool {
            name: "expand_graph".to_string(),
            description: "Expand connections from nodes. Use after search to explore relationships.".to_string(),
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
                        "description": "How many hops (1-3)",
                        "default": 1
                    }
                },
                "required": ["seeds"]
            }),
        },
        Tool {
            name: "get_document_history".to_string(),
            description: "Get the history of a document across all snapshots. Shows when it first appeared and how it changed over time. Useful for understanding evolution.".to_string(),
            parameters: json!({
                "type": "object",
                "properties": {
                    "id": {
                        "type": "string",
                        "description": "Document ID to get history for"
                    }
                },
                "required": ["id"]
            }),
        },
        Tool {
            name: "compare_snapshots".to_string(),
            description: "Compare a document between two snapshots to see what changed. Returns the differences in fields.".to_string(),
            parameters: json!({
                "type": "object",
                "properties": {
                    "id": {
                        "type": "string",
                        "description": "Document ID to compare"
                    },
                    "snapshot1": {
                        "type": "string",
                        "description": "First snapshot ID (earlier)"
                    },
                    "snapshot2": {
                        "type": "string",
                        "description": "Second snapshot ID (later)"
                    }
                },
                "required": ["id", "snapshot1", "snapshot2"]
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
