# LLM Chat Feature - Implementation Plan

## Overview
Add an optional LLM chat tab to the visualizer that can search documents and trigger graph updates, creating a transparent AI interaction where users see exactly what context the LLM is working with.

## Architecture

```
┌─────────────────────────────────────────────────────────────┐
│ visualizer.html                                             │
│  ┌─────────────────────────────────────────────────────────┐│
│  │ [🔍 Search]  [🤖 Chat]    ← tab toggle                  ││
│  ├─────────────────────────────────────────────────────────┤│
│  │                                                         ││
│  │  Search tab: existing search UI                         ││
│  │  Chat tab: message list + input                         ││
│  │                                                         ││
│  └─────────────────────────────────────────────────────────┘│
└─────────────────────────────────────────────────────────────┘
         │
         │ POST /admin/api/chat/:collection (SSE)
         ▼
┌─────────────────────────────────────────────────────────────┐
│ Rust Backend                                                │
│  ┌─────────────────┐  ┌─────────────────┐                  │
│  │ Chat Handler    │──│ Gemini Client   │                  │
│  │ (SSE stream)    │  │ (tool-use API)  │                  │
│  └────────┬────────┘  └─────────────────┘                  │
│           │                                                 │
│           │ tool_call: search_documents                     │
│           ▼                                                 │
│  ┌─────────────────┐                                       │
│  │ Existing Search │ ← reuses current search logic         │
│  │ Infrastructure  │                                       │
│  └─────────────────┘                                       │
└─────────────────────────────────────────────────────────────┘
```

## SSE Event Protocol

```typescript
// Tool call - frontend should trigger visualizer
{ "type": "tool_call", "id": "call_123", "name": "search_documents", "args": { "query": "auth" } }

// Tool result - for display/debugging
{ "type": "tool_result", "id": "call_123", "result": { "found": 5, "hits": [...] } }

// Content streaming
{ "type": "content", "text": "I found 5 nodes..." }

// Completion
{ "type": "done" }

// Error
{ "type": "error", "message": "..." }
```

## Environment Variables

```bash
# Enable LLM chat feature
BRANEDB_LLM_ENABLED=true

# Provider selection (future: openai, anthropic)
BRANEDB_LLM_PROVIDER=gemini

# API key for Gemini
BRANEDB_GEMINI_API_KEY=your-api-key-here
```

## File Changes

### 1. `crates/server/Cargo.toml`
Add dependencies:
- `reqwest` - HTTP client for Gemini API
- `futures` - For SSE streaming
- `async-stream` - For creating SSE streams

### 2. `crates/server/src/llm/mod.rs` (new)
```rust
mod config;
mod gemini;
mod tools;

pub use config::LlmConfig;
pub use gemini::GeminiClient;
```

### 3. `crates/server/src/llm/config.rs` (new)
- `LlmConfig` struct with provider, api_key, enabled flag
- `LlmConfig::from_env()` constructor

### 4. `crates/server/src/llm/gemini.rs` (new)
- Gemini API client with tool-use support
- Streaming response handling
- Tool definitions for BraneDB operations

### 5. `crates/server/src/llm/tools.rs` (new)
Tool definitions:
- `search_documents(query, type_filter?, max_results?)` - Search via FTS5
- `get_document(id)` - Fetch full document
- `expand_graph(seeds, depth)` - Get connected nodes

### 6. `crates/server/src/admin/routes.rs`
Add new route:
```rust
.route("/api/chat/:collection", post(chat_stream))
```

New handler `chat_stream`:
- Accept messages array + collection
- Stream SSE events
- Execute tools using existing search infrastructure

### 7. `crates/server/src/admin/templates.rs`
Update `VisualizerTemplate`:
```rust
pub struct VisualizerTemplate {
    pub collection: String,
    pub llm_enabled: bool,  // NEW
}
```

### 8. `crates/server/src/main.rs`
- Load LLM config from env
- Pass to AppState
- Inject into visualizer template

### 9. `crates/server/templates/visualizer.html`
Frontend changes:
- Tab switcher UI (Search | Chat)
- Chat message container
- Chat input with send button
- SSE event listener
- Tool call → `performSearch()` bridge
- Bot activity indicator (🤖 with states)
- CSS for chat UI

## LLM Tools Schema (Gemini format)

```json
{
  "function_declarations": [
    {
      "name": "search_documents",
      "description": "Search for documents in the database using full-text search. Results will be displayed in the graph visualizer.",
      "parameters": {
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
      }
    },
    {
      "name": "get_document",
      "description": "Get the full content of a specific document by ID",
      "parameters": {
        "type": "object",
        "properties": {
          "id": {
            "type": "string",
            "description": "The document ID to retrieve"
          }
        },
        "required": ["id"]
      }
    },
    {
      "name": "expand_graph",
      "description": "Expand the graph from seed nodes to find connected documents",
      "parameters": {
        "type": "object",
        "properties": {
          "seeds": {
            "type": "array",
            "items": { "type": "string" },
            "description": "Document IDs to expand from"
          },
          "depth": {
            "type": "integer",
            "description": "How many hops to traverse (1-3 recommended)"
          }
        },
        "required": ["seeds"]
      }
    }
  ]
}
```

## System Prompt (Dynamic)

Generated per-collection with actual metadata:

```
You are a helpful assistant for exploring the "{collection}" collection in BraneDB.

## About this data
- Document types: {types}
- Total documents: {count}
- Snapshots: {snapshot_count} (temporal history)

## What the user sees
The visualizer shows a timeline of snapshots as a carousel. When you search:
- Matching nodes highlight across ALL snapshots
- "Strings" (dashed lines) show how nodes changed over time
- Color badges indicate: 🟢 created, 🟠 modified, 🔴 deleted

Your searches affect the entire timeline view, not just the latest state.
The user can see exactly which snapshots contain your results and how
those documents evolved.

## Tools
- search_documents: Find documents (results shown across all snapshots)
- get_document: Read full document content
- expand_graph: Explore connections from specific nodes

Be concise. Reference specific document IDs when relevant.
```

## UI Mockup

```
┌─────────────────────────────────────────┐
│ [🔍 Search]  [🤖 Chat]                  │  ← tabs
├─────────────────────────────────────────┤
│                                         │
│ ┌─────────────────────────────────────┐ │
│ │ You                                 │ │
│ │ What files import the auth module?  │ │
│ └─────────────────────────────────────┘ │
│                                         │
│ ┌─────────────────────────────────────┐ │
│ │ 🤖 Assistant                        │ │
│ │ ┌─────────────────────────────────┐ │ │
│ │ │ 🔍 Searching "auth module"...   │ │ │  ← tool indicator
│ │ └─────────────────────────────────┘ │ │
│ │                                     │ │
│ │ I found 3 files that import auth:   │ │
│ │ • file:login.ts                     │ │
│ │ • file:middleware.ts                │ │
│ │ • file:api/routes.ts                │ │
│ └─────────────────────────────────────┘ │
│                                         │
├─────────────────────────────────────────┤
│ [Type a message...              ] [Send]│
└─────────────────────────────────────────┘
```

## Testing Plan

1. **Unit tests**: Gemini client tool parsing
2. **Integration test**: Chat endpoint with mock LLM
3. **Manual E2E**:
   - Ask "what types exist?" → should search
   - Ask "show me files related to X" → graph updates
   - Verify streaming works smoothly
   - Test with LLM disabled (tab hidden)

## Future Extensions

- [ ] OpenAI provider
- [ ] Anthropic provider
- [ ] Chat history persistence
- [ ] Export conversation
- [ ] Multi-turn tool use refinement
- [ ] Cost tracking / rate limiting
