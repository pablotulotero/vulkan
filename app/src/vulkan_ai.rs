//! Direct access to an OpenAI-compatible chat-completions endpoint (DigitalOcean Serverless
//! Inference by default) that backs the chat panel and natural-language command search.
//!
//! The configuration, including the access key, lives in the OS keyring as a single JSON value.
//! `VULKAN_AI_API_KEY`, `VULKAN_AI_MODEL` and `VULKAN_AI_BASE_URL` override it.

use std::sync::{LazyLock, RwLock};
use std::time::Duration;

use serde::{Deserialize, Serialize};
use warpui::AppContext;
use warpui_extras::secure_storage::{AppContextExt, Error as SecureStorageError};

use crate::ai_assistant::execution_context::WarpAiExecutionContext;
use crate::ai_assistant::utils::TranscriptPart;
use crate::ai_assistant::{AIGeneratedCommand, AIGeneratedCommandParameter};

pub const DEFAULT_BASE_URL: &str = "https://inference.do-ai.run/v1";
pub const DEFAULT_MODEL: &str = "anthropic-claude-sonnet-5.5";

const SECURE_STORAGE_KEY: &str = "VulkanAiConfig";
const REQUEST_TIMEOUT: Duration = Duration::from_secs(120);
const CHAT_MAX_TOKENS: u32 = 4096;
const COMMANDS_MAX_TOKENS: u32 = 1024;

const CHAT_SYSTEM_PROMPT: &str = "You are an assistant built into a terminal emulator. Help the \
user with shell commands, scripts, developer tooling and the operating system. Be concise, put \
commands and code in fenced code blocks, and answer in the language the user writes in.";

const COMMANDS_SYSTEM_PROMPT: &str = "You translate a request written in natural language into \
shell commands for the user's terminal. Reply with JSON only, no prose and no code fences, \
shaped as {\"commands\":[{\"command\":\"...\",\"description\":\"...\",\"parameters\":[{\"id\":\"...\",\
\"description\":\"...\"}]}]}. Give between one and three commands, most relevant first. Write \
every variable part of a command as {{id}} and list it in `parameters`; use an empty list when \
there are none. Write each `description` in the language of the request, in one short sentence.";

/// The persisted connection settings. The key is never logged: `Debug` is implemented by hand.
#[derive(Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct VulkanAiConfig {
    pub api_key: String,
    #[serde(default)]
    pub base_url: String,
    #[serde(default)]
    pub model: String,
}

impl std::fmt::Debug for VulkanAiConfig {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("VulkanAiConfig")
            .field("api_key", &"<redacted>")
            .field("base_url", &self.base_url)
            .field("model", &self.model)
            .finish()
    }
}

impl VulkanAiConfig {
    fn base_url(&self) -> &str {
        match self.base_url.trim() {
            "" => DEFAULT_BASE_URL,
            url => url.trim_end_matches('/'),
        }
    }

    fn model(&self) -> &str {
        match self.model.trim() {
            "" => DEFAULT_MODEL,
            model => model,
        }
    }
}

static CONFIG: LazyLock<RwLock<VulkanAiConfig>> =
    LazyLock::new(|| RwLock::new(VulkanAiConfig::default()));

/// The stored configuration with environment overrides applied, or `None` without a key.
pub fn current_config() -> Option<VulkanAiConfig> {
    let mut config = CONFIG.read().map(|config| config.clone()).unwrap_or_default();
    let env = |name: &str| std::env::var(name).ok().filter(|value| !value.trim().is_empty());
    if let Some(key) = env("VULKAN_AI_API_KEY") {
        config.api_key = key;
    }
    if let Some(model) = env("VULKAN_AI_MODEL") {
        config.model = model;
    }
    if let Some(url) = env("VULKAN_AI_BASE_URL") {
        config.base_url = url;
    }
    (!config.api_key.trim().is_empty()).then_some(config)
}

pub fn is_configured() -> bool {
    current_config().is_some()
}

/// Loads the stored configuration from the keyring into memory.
pub fn load(ctx: &AppContext) {
    match ctx.secure_storage().read_value(SECURE_STORAGE_KEY) {
        Ok(json) => match serde_json::from_str::<VulkanAiConfig>(&json) {
            Ok(config) => set_in_memory(config),
            Err(_) => log::warn!("Ignoring unreadable Vulkan AI configuration in the keyring"),
        },
        Err(SecureStorageError::NotFound) => {}
        Err(error) => log::warn!("Could not read the Vulkan AI configuration: {error}"),
    }
}

/// Saves the configuration to the keyring. An empty key removes it.
pub fn save(config: VulkanAiConfig, ctx: &AppContext) -> Result<(), SecureStorageError> {
    if config.api_key.trim().is_empty() {
        ctx.secure_storage().remove_value(SECURE_STORAGE_KEY)?;
        set_in_memory(VulkanAiConfig::default());
        return Ok(());
    }
    let json = serde_json::to_string(&config).map_err(|error| SecureStorageError::Unknown(error.into()))?;
    ctx.secure_storage().write_value(SECURE_STORAGE_KEY, &json)?;
    set_in_memory(config);
    Ok(())
}

fn set_in_memory(config: VulkanAiConfig) {
    if let Ok(mut current) = CONFIG.write() {
        *current = config;
    }
}

#[derive(Debug, thiserror::Error)]
pub enum VulkanAiError {
    #[error("No AI access key is configured. Add one in Settings > AI.")]
    NotConfigured,
    #[error("The AI endpoint rejected the access key. Check it in Settings > AI.")]
    Unauthorized,
    #[error("The AI endpoint is rate limiting requests. Try again in a moment.")]
    RateLimited,
    #[error("The AI endpoint returned an error: {0}")]
    Provider(String),
    #[error("Could not reach the AI endpoint: {0}")]
    Network(String),
    #[error("The AI endpoint returned an unexpected response.")]
    BadResponse,
}

#[derive(Serialize)]
struct ChatMessage<'a> {
    role: &'a str,
    content: String,
}

#[derive(Serialize)]
struct ChatRequest<'a> {
    model: &'a str,
    messages: Vec<ChatMessage<'a>>,
    max_tokens: u32,
}

#[derive(Deserialize)]
struct ChatResponse {
    #[serde(default)]
    choices: Vec<ChatChoice>,
}

#[derive(Deserialize)]
struct ChatChoice {
    message: ChatChoiceMessage,
    finish_reason: Option<String>,
}

#[derive(Deserialize)]
struct ChatChoiceMessage {
    content: Option<String>,
}

#[derive(Deserialize)]
struct ErrorBody {
    message: Option<String>,
    error: Option<ErrorDetail>,
}

#[derive(Deserialize)]
#[serde(untagged)]
enum ErrorDetail {
    Text(String),
    Object { message: Option<String> },
}

pub struct ChatReply {
    pub text: String,
    pub truncated: bool,
}

fn provider_message(body: &str) -> String {
    let parsed = serde_json::from_str::<ErrorBody>(body).ok();
    let message = parsed.and_then(|body| {
        body.message.or(match body.error {
            Some(ErrorDetail::Text(text)) => Some(text),
            Some(ErrorDetail::Object { message }) => message,
            None => None,
        })
    });
    message.unwrap_or_else(|| body.chars().take(300).collect())
}

fn parse_reply(body: &str) -> Result<ChatReply, VulkanAiError> {
    let response: ChatResponse = serde_json::from_str(body).map_err(|_| VulkanAiError::BadResponse)?;
    let choice = response.choices.into_iter().next().ok_or(VulkanAiError::BadResponse)?;
    let text = choice.message.content.ok_or(VulkanAiError::BadResponse)?;
    Ok(ChatReply {
        text,
        truncated: choice.finish_reason.as_deref() == Some("length"),
    })
}

async fn complete(
    messages: Vec<ChatMessage<'_>>,
    max_tokens: u32,
) -> Result<ChatReply, VulkanAiError> {
    let config = current_config().ok_or(VulkanAiError::NotConfigured)?;
    let request = ChatRequest {
        model: config.model(),
        messages,
        max_tokens,
    };
    let client = http_client::Client::new_external();
    let response = client
        .post(format!("{}/chat/completions", config.base_url()))
        .bearer_auth(config.api_key.trim())
        .timeout(REQUEST_TIMEOUT)
        .json(&request)
        .send()
        .await
        .map_err(|error| VulkanAiError::Network(error.without_url().to_string()))?;

    let status = response.status();
    let body = response
        .text()
        .await
        .map_err(|error| VulkanAiError::Network(error.without_url().to_string()))?;
    match status.as_u16() {
        200..=299 => parse_reply(&body),
        401 | 403 => Err(VulkanAiError::Unauthorized),
        429 => Err(VulkanAiError::RateLimited),
        _ => Err(VulkanAiError::Provider(provider_message(&body))),
    }
}

fn context_note(context: Option<&WarpAiExecutionContext>) -> String {
    let Some(context) = context else {
        return String::new();
    };
    let mut note = format!("\nThe user's shell is {}", context.shell_name);
    if let Some(version) = &context.shell_version {
        note.push_str(&format!(" {version}"));
    }
    if let Some(os) = context.os.category.as_deref() {
        note.push_str(&format!(" on {os}"));
    }
    if let Some(distribution) = context.os.distribution.as_deref() {
        note.push_str(&format!(" ({distribution})"));
    }
    note.push('.');
    note
}

/// Answers `prompt` given the earlier turns of the conversation.
pub async fn answer_dialogue(
    transcript: &[TranscriptPart],
    prompt: String,
    context: Option<&WarpAiExecutionContext>,
) -> Result<ChatReply, VulkanAiError> {
    let mut messages = vec![ChatMessage {
        role: "system",
        content: format!("{CHAT_SYSTEM_PROMPT}{}", context_note(context)),
    }];
    for part in transcript {
        messages.push(ChatMessage {
            role: "user",
            content: part.raw_user_prompt().to_owned(),
        });
        messages.push(ChatMessage {
            role: "assistant",
            content: part.raw_assistant_answer().to_owned(),
        });
    }
    messages.push(ChatMessage {
        role: "user",
        content: prompt,
    });
    complete(messages, CHAT_MAX_TOKENS).await
}

#[derive(Deserialize)]
struct CommandsPayload {
    #[serde(default)]
    commands: Vec<CommandPayload>,
}

#[derive(Deserialize)]
struct CommandPayload {
    command: String,
    #[serde(default)]
    description: String,
    #[serde(default)]
    parameters: Vec<ParameterPayload>,
}

#[derive(Deserialize)]
struct ParameterPayload {
    id: String,
    #[serde(default)]
    description: String,
}

/// Models sometimes wrap JSON in prose or code fences; take the outermost object.
fn extract_json_object(text: &str) -> Option<&str> {
    let start = text.find('{')?;
    let end = text.rfind('}')?;
    (start < end).then(|| &text[start..=end])
}

fn parse_commands(text: &str) -> Result<Vec<AIGeneratedCommand>, VulkanAiError> {
    let json = extract_json_object(text).ok_or(VulkanAiError::BadResponse)?;
    let payload: CommandsPayload = serde_json::from_str(json).map_err(|_| VulkanAiError::BadResponse)?;
    Ok(payload
        .commands
        .into_iter()
        .filter(|command| !command.command.trim().is_empty())
        .map(|command| {
            AIGeneratedCommand::new(
                command.command,
                command.description,
                command
                    .parameters
                    .into_iter()
                    .map(|parameter| AIGeneratedCommandParameter::new(parameter.id, parameter.description))
                    .collect(),
            )
        })
        .collect())
}

/// Translates a natural-language request into candidate shell commands.
pub async fn commands_from_natural_language(
    prompt: String,
    context: Option<&WarpAiExecutionContext>,
) -> Result<Vec<AIGeneratedCommand>, VulkanAiError> {
    let messages = vec![
        ChatMessage {
            role: "system",
            content: format!("{COMMANDS_SYSTEM_PROMPT}{}", context_note(context)),
        },
        ChatMessage {
            role: "user",
            content: prompt,
        },
    ];
    let reply = complete(messages, COMMANDS_MAX_TOKENS).await?;
    parse_commands(&reply.text)
}

#[cfg(test)]
#[path = "vulkan_ai_tests.rs"]
mod tests;
