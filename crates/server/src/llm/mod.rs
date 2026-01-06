//! LLM integration for BraneDB chat feature
//!
//! Provides a chat interface that can search documents and explore the graph,
//! with results displayed in the visualizer.

mod config;
mod gemini;
mod tools;

pub use config::LlmConfig;
pub use gemini::{ChatEvent, ChatMessage, ChatRequest, GeminiClient};
pub use tools::{Tool, ToolCall, ToolResult};
