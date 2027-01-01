use serde_json::json;

use crate::{
    actions::{READ_SCOPE, WRITE_SCOPE, required_scope_for, required_scope_for_action},
    token_limit::MAX_RESPONSE_BYTES,
};

use super::{
    internal_tool_error_message, reject_unknown_action_before_scope, scope_satisfied,
    tool_result_from_json,
};

fn scopes(s: &[&str]) -> Vec<String> {
    s.iter().map(|x| x.to_string()).collect()
}

#[test]
fn read_scope_satisfies_read_requirement() {
    assert!(scope_satisfied(&scopes(&[READ_SCOPE]), READ_SCOPE));
}

#[test]
fn write_scope_satisfies_read_requirement() {
    assert!(
        scope_satisfied(&scopes(&[WRITE_SCOPE]), READ_SCOPE),
        "write scope should include read access"
    );
}

#[test]
fn empty_scopes_denied() {
    assert!(!scope_satisfied(&[], READ_SCOPE));
}

#[test]
fn unrelated_scope_denied() {
    assert!(!scope_satisfied(&scopes(&["other:scope"]), READ_SCOPE));
}

#[test]
fn read_scope_does_not_satisfy_write() {
    assert!(
        !scope_satisfied(&scopes(&[READ_SCOPE]), WRITE_SCOPE),
        "read scope must not satisfy write requirement"
    );
}

#[test]
fn status_requires_read_scope() {
    assert_eq!(required_scope_for_action("status"), Some(READ_SCOPE));
}

#[test]
fn container_scope_is_selected_per_subaction() {
    assert_eq!(
        required_scope_for("container", Some("list")),
        Some(READ_SCOPE)
    );
    assert_eq!(
        required_scope_for("container", Some("delete")),
        Some(WRITE_SCOPE)
    );
}

#[test]
fn help_requires_no_scope() {
    assert_eq!(required_scope_for_action("help"), None);
}

#[test]
fn unknown_action_gets_deny_scope() {
    use crate::actions::DENY_SCOPE;
    assert_eq!(
        required_scope_for_action("nonexistent_action"),
        Some(DENY_SCOPE)
    );
}

#[test]
fn unknown_action_is_rejected_as_validation_before_scope() {
    let error = reject_unknown_action_before_scope("nonexistent_action")
        .expect_err("unknown action should be invalid params");
    assert!(error.message.contains("unknown rarcane action"));
}

#[test]
fn internal_tool_errors_include_stable_kind() {
    let message = internal_tool_error_message("status");
    assert!(message.contains("kind=execution_error"));
    assert!(message.contains("action='status'"));
}

#[test]
fn tool_result_from_json_applies_response_cap() {
    let result = tool_result_from_json(json!({
        "payload": "x".repeat(MAX_RESPONSE_BYTES + 1)
    }))
    .expect("tool result should serialize");
    let text = result.content[0]
        .as_text()
        .expect("tool result should contain text")
        .text
        .as_str();
    assert!(text.contains("[TRUNCATED"));
}

#[test]
fn all_named_tools_have_scope_appropriate_annotations() {
    use super::rmcp_tool_definitions;
    use crate::actions::{ACTION_SPECS, WRITE_SCOPE};

    let tools = rmcp_tool_definitions().unwrap();
    assert_eq!(tools.len(), ACTION_SPECS.len());
    for (tool, spec) in tools.iter().zip(ACTION_SPECS) {
        let read_only = spec.required_scope != Some(WRITE_SCOPE) && spec.method == "GET";
        let annotations = tool.annotations.as_ref().expect("named tool annotations");
        assert_eq!(annotations.read_only_hint, Some(read_only));
        assert_eq!(annotations.destructive_hint, Some(!read_only));
        assert!(
            tool.description
                .as_ref()
                .is_some_and(|d| !d.trim().is_empty())
        );
    }
}
