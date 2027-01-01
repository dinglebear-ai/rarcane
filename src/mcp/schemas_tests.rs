use super::{normalize_tool_args, operation_name, tool_definitions};
use crate::actions::{ACTION_SPECS, ArcaneAction, spec_for};
use serde_json::{Value, json};
use std::collections::BTreeSet;

fn schema(name: &str) -> &'static Value {
    &tool_definitions()
        .iter()
        .find(|tool| tool["name"] == name)
        .expect("operation exists")["inputSchema"]
}

#[test]
fn every_spec_has_exactly_one_operation_schema() {
    let names: BTreeSet<_> = tool_definitions()
        .iter()
        .map(|tool| tool["name"].as_str().unwrap())
        .collect();
    assert_eq!(names.len(), ACTION_SPECS.len());
    assert!(!names.contains("arcane"));
    for spec in ACTION_SPECS {
        let name = operation_name(spec);
        assert!(names.contains(name.as_str()));
        assert_eq!(schema(&name)["additionalProperties"], false);
        let args = normalize_tool_args(&name, json!({})).unwrap();
        let action = ArcaneAction::from_mcp_args(&args).unwrap();
        assert_eq!(
            spec_for(&action.action, action.subaction.as_deref()).unwrap(),
            spec
        );
    }
}

#[test]
fn operations_have_distinct_required_fields() {
    assert_eq!(
        schema("arcane_container_get")["required"],
        json!(["envId", "id"])
    );
    assert_eq!(
        schema("arcane_container_list")["required"],
        json!(["envId"])
    );
    let restore = schema("arcane_volume_restore");
    assert_eq!(
        restore["properties"]["params"]["properties"]["backupId"]["type"],
        "string"
    );
    assert_eq!(
        restore["properties"]["params"]["properties"]["confirm"]["const"],
        true
    );
    assert!(
        restore["required"]
            .as_array()
            .unwrap()
            .contains(&json!("params"))
    );
    assert_eq!(
        schema("arcane_environment_get")["anyOf"],
        json!([{"required":["id"]},{"required":["envId"]}])
    );
}

#[test]
fn explicit_operation_does_not_accept_dispatch_overrides() {
    let args =
        normalize_tool_args("arcane_container_get", json!({"envId":"local", "id":"c"})).unwrap();
    assert_eq!(
        args,
        json!({"action": "container", "subaction":"get", "envId":"local", "id":"c"})
    );
    assert!(normalize_tool_args("arcane_container_get", json!({"action":"help"})).is_err());
    assert!(normalize_tool_args("arcane_container_get", json!({"subaction":"delete"})).is_err());
    assert!(normalize_tool_args("arcane_unknown", json!({})).is_err());
    assert_eq!(
        normalize_tool_args("arcane", json!({"action":"help"})).unwrap(),
        json!({"action":"help"})
    );
    assert_eq!(
        normalize_tool_args("arcane_help", json!({"family":"container"})).unwrap(),
        json!({"action":"help","subaction":"container"})
    );
}
