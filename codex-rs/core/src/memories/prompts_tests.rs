use super::*;
use crate::models_manager::model_info::model_info_from_slug;
use chrono::DateTime;
use codex_protocol::ThreadId;
use codex_state::Stage1OutputRef;
use tempfile::TempDir;
use tokio::runtime::Runtime;

#[test]
fn build_stage_one_input_message_truncates_rollout_using_model_context_window() {
    let input = format!("{}{}{}", "a".repeat(700_000), "middle", "z".repeat(700_000));
    let mut model_info = model_info_from_slug("gpt-5.2-codex");
    model_info.context_window = Some(123_000);
    let expected_rollout_token_limit = usize::try_from(
        ((123_000_i64 * model_info.effective_context_window_percent) / 100)
            * phase_one::CONTEXT_WINDOW_PERCENT
            / 100,
    )
    .unwrap();
    let expected_truncated = truncate_text(
        &input,
        TruncationPolicy::Tokens(expected_rollout_token_limit),
    );
    let message = build_stage_one_input_message(
        &model_info,
        Path::new("/tmp/rollout.jsonl"),
        Path::new("/tmp"),
        &input,
    )
    .unwrap();

    assert!(expected_truncated.contains("tokens truncated"));
    assert!(expected_truncated.starts_with('a'));
    assert!(expected_truncated.ends_with('z'));
    assert!(message.contains(&expected_truncated));
}

#[test]
fn build_stage_one_input_message_uses_default_limit_when_model_context_window_missing() {
    let input = format!("{}{}{}", "a".repeat(700_000), "middle", "z".repeat(700_000));
    let mut model_info = model_info_from_slug("gpt-5.2-codex");
    model_info.context_window = None;
    let expected_truncated = truncate_text(
        &input,
        TruncationPolicy::Tokens(phase_one::DEFAULT_STAGE_ONE_ROLLOUT_TOKEN_LIMIT),
    );
    let message = build_stage_one_input_message(
        &model_info,
        Path::new("/tmp/rollout.jsonl"),
        Path::new("/tmp"),
        &input,
    )
    .unwrap();

    assert!(message.contains(&expected_truncated));
}

#[test]
fn build_consolidation_prompt_renders_template_values() {
    let thread_id = "019c6e27-e55b-73d1-87d8-4e01f1f75043";
    let selection = Phase2InputSelection {
        selected: Vec::new(),
        previous_selected: Vec::new(),
        retained_thread_ids: Default::default(),
        removed: vec![Stage1OutputRef {
            thread_id: ThreadId::try_from(thread_id.to_string()).unwrap(),
            source_updated_at: DateTime::from_timestamp(456, 0).unwrap(),
            rollout_slug: Some("rollout".to_string()),
        }],
    };

    let prompt = build_consolidation_prompt(Path::new("/tmp/memories"), &selection);

    assert!(prompt.contains("under /tmp/memories/"));
    assert!(prompt.contains(&format!("thread_id={thread_id}")));
    assert!(prompt.contains("rollout"));
    assert!(!prompt.contains("{{"));
}

#[test]
fn build_memory_tool_developer_instructions_renders_template_values() {
    let tempdir = TempDir::new().unwrap();
    let memory_root = memory_root(tempdir.path());
    std::fs::create_dir_all(&memory_root).unwrap();
    std::fs::write(
        memory_root.join("memory_summary.md"),
        "Use the fast path first.\n",
    )
    .unwrap();

    let instructions = Runtime::new()
        .unwrap()
        .block_on(build_memory_tool_developer_instructions(tempdir.path()))
        .unwrap();

    assert!(instructions.contains(memory_root.to_string_lossy().as_ref()));
    assert!(instructions.contains("Use the fast path first."));
    assert!(!instructions.contains("{{"));
}
