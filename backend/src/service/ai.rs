use crate::db::models::{AiConfig, ChatMessage, ChatResponse};
use crate::error::AppError;

/// Send a simple test message to the configured LLM to verify connectivity.
///
/// Returns the LLM's reply text on success.
pub async fn test_config(config: &AiConfig) -> Result<String, AppError> {
    match config.provider.as_str() {
        "anthropic" => call_anthropic_test(config).await,
        _ => call_openai_test(config).await,
    }
}

/// Send a chat request with a system prompt to the configured LLM.
///
/// Returns a `ChatResponse` containing the assistant's reply and the model name.
pub async fn chat(
    config: &AiConfig,
    system_prompt: &str,
    messages: &[ChatMessage],
) -> Result<ChatResponse, AppError> {
    match config.provider.as_str() {
        "anthropic" => call_anthropic_chat(config, system_prompt, messages).await,
        _ => call_openai_chat(config, system_prompt, messages).await,
    }
}

// ---------------------------------------------------------------------------
// OpenAI-compatible API
// ---------------------------------------------------------------------------

/// OpenAI-compatible test: send a simple "hello" message.
async fn call_openai_test(config: &AiConfig) -> Result<String, AppError> {
    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(60))
        .build()
        .map_err(|e| AppError::LlmApi(format!("Failed to create HTTP client: {}", e)))?;

    let req_body = serde_json::json!({
        "model": config.model,
        "messages": [
            {"role": "user", "content": "请回复'连接成功'四个字"}
        ],
        "temperature": 0.7,
    });

    let resp = client
        .post(format!(
            "{}/chat/completions",
            config.api_base.trim_end_matches('/')
        ))
        .header("Authorization", format!("Bearer {}", config.api_key))
        .json(&req_body)
        .send()
        .await
        .map_err(|e| AppError::LlmApi(format!("LLM request failed: {}", e)))?;

    let resp_json: serde_json::Value = resp
        .json()
        .await
        .map_err(|e| AppError::LlmApi(format!("Failed to parse LLM response: {}", e)))?;

    let reply = resp_json["choices"][0]["message"]["content"]
        .as_str()
        .ok_or_else(|| {
            AppError::LlmApi(
                "LLM response missing 'choices[0].message.content'".to_string(),
            )
        })?
        .to_string();

    Ok(reply)
}

/// OpenAI-compatible chat with system prompt and user messages.
async fn call_openai_chat(
    config: &AiConfig,
    system_prompt: &str,
    messages: &[ChatMessage],
) -> Result<ChatResponse, AppError> {
    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(60))
        .build()
        .map_err(|e| AppError::LlmApi(format!("Failed to create HTTP client: {}", e)))?;

    // Build messages array with system prompt first, then user messages.
    let mut messages_json: Vec<serde_json::Value> = Vec::with_capacity(messages.len() + 1);
    messages_json.push(serde_json::json!({"role": "system", "content": system_prompt}));
    for msg in messages {
        messages_json.push(serde_json::json!({"role": msg.role, "content": msg.content}));
    }

    let req_body = serde_json::json!({
        "model": config.model,
        "messages": messages_json,
        "temperature": 0.7,
    });

    let resp = client
        .post(format!(
            "{}/chat/completions",
            config.api_base.trim_end_matches('/')
        ))
        .header("Authorization", format!("Bearer {}", config.api_key))
        .json(&req_body)
        .send()
        .await
        .map_err(|e| AppError::LlmApi(format!("LLM request failed: {}", e)))?;

    let resp_json: serde_json::Value = resp
        .json()
        .await
        .map_err(|e| AppError::LlmApi(format!("Failed to parse LLM response: {}", e)))?;

    let reply = resp_json["choices"][0]["message"]["content"]
        .as_str()
        .ok_or_else(|| {
            AppError::LlmApi(
                "LLM response missing 'choices[0].message.content'".to_string(),
            )
        })?
        .to_string();

    Ok(ChatResponse {
        reply,
        model: config.model.clone(),
    })
}

// ---------------------------------------------------------------------------
// Anthropic Messages API
// ---------------------------------------------------------------------------

/// Anthropic test: send a simple "hello" message.
async fn call_anthropic_test(config: &AiConfig) -> Result<String, AppError> {
    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(60))
        .build()
        .map_err(|e| AppError::LlmApi(format!("Failed to create HTTP client: {}", e)))?;

    let req_body = serde_json::json!({
        "model": config.model,
        "system": "You are a helpful assistant.",
        "messages": [
            {"role": "user", "content": "请回复'连接成功'四个字"}
        ],
        "max_tokens": 2048,
    });

    let resp = client
        .post(format!(
            "{}/messages",
            config.api_base.trim_end_matches('/')
        ))
        .header("x-api-key", &config.api_key)
        .header("anthropic-version", "2023-06-01")
        .json(&req_body)
        .send()
        .await
        .map_err(|e| AppError::LlmApi(format!("LLM request failed: {}", e)))?;

    let resp_json: serde_json::Value = resp
        .json()
        .await
        .map_err(|e| AppError::LlmApi(format!("Failed to parse LLM response: {}", e)))?;

    let reply = resp_json["content"][0]["text"]
        .as_str()
        .ok_or_else(|| {
            AppError::LlmApi("LLM response missing 'content[0].text'".to_string())
        })?
        .to_string();

    Ok(reply)
}

/// Anthropic chat with system prompt and user messages.
async fn call_anthropic_chat(
    config: &AiConfig,
    system_prompt: &str,
    messages: &[ChatMessage],
) -> Result<ChatResponse, AppError> {
    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(60))
        .build()
        .map_err(|e| AppError::LlmApi(format!("Failed to create HTTP client: {}", e)))?;

    // Build user messages from the chat messages.
    let user_messages: Vec<serde_json::Value> = messages
        .iter()
        .map(|m| serde_json::json!({"role": m.role, "content": m.content}))
        .collect();

    let req_body = serde_json::json!({
        "model": config.model,
        "system": system_prompt,
        "messages": user_messages,
        "max_tokens": 2048,
    });

    let resp = client
        .post(format!(
            "{}/messages",
            config.api_base.trim_end_matches('/')
        ))
        .header("x-api-key", &config.api_key)
        .header("anthropic-version", "2023-06-01")
        .json(&req_body)
        .send()
        .await
        .map_err(|e| AppError::LlmApi(format!("LLM request failed: {}", e)))?;

    let resp_json: serde_json::Value = resp
        .json()
        .await
        .map_err(|e| AppError::LlmApi(format!("Failed to parse LLM response: {}", e)))?;

    let reply = resp_json["content"][0]["text"]
        .as_str()
        .ok_or_else(|| {
            AppError::LlmApi("LLM response missing 'content[0].text'".to_string())
        })?
        .to_string();

    Ok(ChatResponse {
        reply,
        model: config.model.clone(),
    })
}
