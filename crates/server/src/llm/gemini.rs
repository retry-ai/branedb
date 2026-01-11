//! Gemini API client with streaming and tool-use support

use futures::StreamExt;
use reqwest::Client;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use super::tools::{tools_to_gemini_format, ToolCall, ToolResult};

/// A chat message
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChatMessage {
    pub role: String, // "user" or "model"
    pub content: String,
}

/// Request body for chat endpoint
#[derive(Debug, Clone, Deserialize)]
pub struct ChatRequest {
    pub messages: Vec<ChatMessage>,
    #[serde(default)]
    pub system_prompt: Option<String>,
}

/// SSE event types sent to the frontend
#[derive(Debug, Clone, Serialize)]
#[serde(tag = "type")]
pub enum ChatEvent {
    #[serde(rename = "tool_call")]
    ToolCall {
        id: String,
        name: String,
        args: Value,
    },
    #[serde(rename = "tool_result")]
    ToolResult { id: String, result: Value },
    #[serde(rename = "content")]
    Content { text: String },
    #[serde(rename = "done")]
    Done,
    #[serde(rename = "error")]
    Error { message: String },
}

/// Gemini API client
pub struct GeminiClient {
    client: Client,
    api_key: String,
    model: String,
}

impl GeminiClient {
    pub fn new(api_key: String, model: String) -> Self {
        Self {
            client: Client::new(),
            api_key,
            model,
        }
    }

    /// Generate a response with potential tool use
    /// Returns events that should be streamed to the client
    pub async fn chat(
        &self,
        messages: &[ChatMessage],
        system_prompt: Option<&str>,
        tool_executor: impl Fn(&ToolCall) -> Option<ToolResult>,
    ) -> Result<Vec<ChatEvent>, String> {
        let mut events = Vec::new();
        let mut conversation = self.build_contents(messages);

        // Add system instruction if provided
        let system_instruction = system_prompt.map(|s| {
            json!({
                "parts": [{ "text": s }]
            })
        });

        // First request
        let response = self
            .send_request(&conversation, system_instruction.as_ref())
            .await?;

        // Process response - may need multiple rounds for tool use
        let mut current_response = response;
        let mut iterations = 0;
        const MAX_ITERATIONS: usize = 10;

        loop {
            iterations += 1;
            if iterations > MAX_ITERATIONS {
                events.push(ChatEvent::Error {
                    message: "Too many tool use iterations".to_string(),
                });
                break;
            }

            // Parse the response
            let (text_parts, tool_calls) = self.parse_response(&current_response)?;

            // Emit any text content
            for text in &text_parts {
                if !text.is_empty() {
                    events.push(ChatEvent::Content { text: text.clone() });
                }
            }

            // If no tool calls, we're done
            if tool_calls.is_empty() {
                break;
            }

            // Process tool calls
            let mut tool_results = Vec::new();
            for call in &tool_calls {
                events.push(ChatEvent::ToolCall {
                    id: call.id.clone(),
                    name: call.name.clone(),
                    args: call.args.clone(),
                });

                // Execute the tool
                if let Some(result) = tool_executor(call) {
                    events.push(ChatEvent::ToolResult {
                        id: result.id.clone(),
                        result: result.result.clone(),
                    });
                    tool_results.push(result);
                }
            }

            // Add model response to conversation
            conversation.push(json!({
                "role": "model",
                "parts": self.build_model_parts(&text_parts, &tool_calls)
            }));

            // Add tool results to conversation
            if !tool_results.is_empty() {
                conversation.push(json!({
                    "role": "user",
                    "parts": tool_results.iter().map(|r| {
                        json!({
                            "functionResponse": {
                                "name": r.name,
                                "response": r.result
                            }
                        })
                    }).collect::<Vec<_>>()
                }));

                // Continue the conversation with tool results
                current_response = self
                    .send_request(&conversation, system_instruction.as_ref())
                    .await?;
            } else {
                break;
            }
        }

        events.push(ChatEvent::Done);
        Ok(events)
    }

    fn build_contents(&self, messages: &[ChatMessage]) -> Vec<Value> {
        messages
            .iter()
            .map(|m| {
                let role = if m.role == "user" { "user" } else { "model" };
                json!({
                    "role": role,
                    "parts": [{ "text": m.content }]
                })
            })
            .collect()
    }

    fn build_model_parts(&self, texts: &[String], tool_calls: &[ToolCall]) -> Vec<Value> {
        let mut parts: Vec<Value> = texts
            .iter()
            .filter(|t| !t.is_empty())
            .map(|t| json!({ "text": t }))
            .collect();

        for call in tool_calls {
            parts.push(json!({
                "functionCall": {
                    "name": call.name,
                    "args": call.args
                }
            }));
        }

        parts
    }

    async fn send_request(
        &self,
        contents: &[Value],
        system_instruction: Option<&Value>,
    ) -> Result<Value, String> {
        // Use API key in header instead of URL to avoid exposure in logs
        let url = format!(
            "https://generativelanguage.googleapis.com/v1beta/models/{}:generateContent",
            self.model
        );

        let mut body = json!({
            "contents": contents,
            "tools": [tools_to_gemini_format()],
            "generationConfig": {
                "temperature": 0.7,
                "maxOutputTokens": 2048
            }
        });

        if let Some(system) = system_instruction {
            body["systemInstruction"] = system.clone();
        }

        let response = self
            .client
            .post(&url)
            .header("Content-Type", "application/json")
            .header("x-goog-api-key", &self.api_key)
            .json(&body)
            .send()
            .await
            .map_err(|e| format!("Request failed: {}", e))?;

        if !response.status().is_success() {
            let status = response.status();
            let text = response.text().await.unwrap_or_default();
            return Err(format!("API error {}: {}", status, text));
        }

        response
            .json()
            .await
            .map_err(|e| format!("Failed to parse response: {}", e))
    }

    fn parse_response(&self, response: &Value) -> Result<(Vec<String>, Vec<ToolCall>), String> {
        let mut texts = Vec::new();
        let mut tool_calls = Vec::new();

        let candidates = response["candidates"]
            .as_array()
            .ok_or("No candidates in response")?;

        for candidate in candidates {
            let parts = candidate["content"]["parts"]
                .as_array()
                .unwrap_or(&Vec::new())
                .clone();

            for part in parts {
                // Check for text
                if let Some(text) = part["text"].as_str() {
                    texts.push(text.to_string());
                }

                // Check for function call
                if let Some(fc) = part.get("functionCall") {
                    let name = fc["name"].as_str().unwrap_or("").to_string();
                    let args = fc["args"].clone();
                    let id = format!("call_{}", rand::random::<u32>());

                    tool_calls.push(ToolCall { id, name, args });
                }
            }
        }

        Ok((texts, tool_calls))
    }
}
