use super::*;

#[test]
fn parses_a_chat_reply() {
    let body = r#"{"choices":[{"index":0,"finish_reason":"stop","message":{"role":"assistant","content":"ls -la"}}]}"#;
    let reply = parse_reply(body).unwrap();
    assert_eq!(reply.text, "ls -la");
    assert!(!reply.truncated);
}

#[test]
fn flags_a_reply_cut_off_by_the_token_limit() {
    let body = r#"{"choices":[{"finish_reason":"length","message":{"content":"partial"}}]}"#;
    assert!(parse_reply(body).unwrap().truncated);
}

#[test]
fn rejects_a_reply_without_choices() {
    assert!(matches!(parse_reply(r#"{"choices":[]}"#), Err(VulkanAiError::BadResponse)));
    assert!(matches!(parse_reply("not json"), Err(VulkanAiError::BadResponse)));
}

#[test]
fn reads_the_provider_error_message_in_both_shapes() {
    assert_eq!(provider_message(r#"{"id":"x","message":"model not found"}"#), "model not found");
    assert_eq!(provider_message(r#"{"error":{"message":"bad request"}}"#), "bad request");
    assert_eq!(provider_message(r#"{"error":"plain"}"#), "plain");
    assert_eq!(provider_message("gateway timeout"), "gateway timeout");
}

#[test]
fn extracts_commands_from_fenced_or_chatty_replies() {
    let text = "Here you go:\n```json\n{\"commands\":[{\"command\":\"du -sh {{dir}}\",\"description\":\"Size of a folder\",\"parameters\":[{\"id\":\"dir\",\"description\":\"Folder\"}]},{\"command\":\"  \",\"description\":\"empty\"}]}\n```";
    let commands = parse_commands(text).unwrap();
    assert_eq!(commands.len(), 1);
}

#[test]
fn rejects_commands_reply_without_json() {
    assert!(matches!(parse_commands("sorry, I cannot"), Err(VulkanAiError::BadResponse)));
}

#[test]
fn falls_back_to_the_default_endpoint_and_model() {
    let config = VulkanAiConfig {
        api_key: "k".into(),
        base_url: "  ".into(),
        model: String::new(),
    };
    assert_eq!(config.base_url(), DEFAULT_BASE_URL);
    assert_eq!(config.model(), DEFAULT_MODEL);
    let custom = VulkanAiConfig {
        api_key: "k".into(),
        base_url: "https://example.test/v1/".into(),
        model: "m".into(),
    };
    assert_eq!(custom.base_url(), "https://example.test/v1");
}

#[test]
fn debug_output_never_contains_the_key() {
    let config = VulkanAiConfig {
        api_key: "sk-do-secret".into(),
        ..Default::default()
    };
    assert!(!format!("{config:?}").contains("sk-do-secret"));
}
