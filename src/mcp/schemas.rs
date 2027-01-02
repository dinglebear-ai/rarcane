//! Operation-specific MCP schemas derived from the shared action registry.

use std::sync::OnceLock;

use serde_json::{Map, Value, json};

use crate::actions::{ACTION_SPECS, ActionSpec, BodyMode, ValidationError, WRITE_SCOPE};

static TOOL_DEFINITIONS: OnceLock<Vec<Value>> = OnceLock::new();

/// Return the published tool catalog, one tool for each action/subaction.
pub(super) fn tool_definitions() -> &'static Vec<Value> {
    TOOL_DEFINITIONS.get_or_init(|| ACTION_SPECS.iter().map(operation_schema).collect())
}

pub(super) fn operation_name(spec: &ActionSpec) -> String {
    let name = match spec.subaction {
        Some(subaction) => format!("arcane_{}_{subaction}", spec.action),
        None => format!("arcane_{}", spec.action),
    };
    name.replace('-', "_")
}

/// Normalize a dedicated name to the same canonical inputs used by the legacy
/// dispatcher. Callers cannot override its operation; the scope check and
/// execution consume this one representation.
pub(super) fn normalize_tool_args(name: &str, args: Value) -> anyhow::Result<Value> {
    if name == "arcane" {
        return Ok(args);
    }
    let spec = ACTION_SPECS
        .iter()
        .find(|spec| operation_name(spec) == name)
        .ok_or_else(|| anyhow::anyhow!("unknown tool: {name}"))?;
    let mut args = args
        .as_object()
        .cloned()
        .ok_or_else(|| ValidationError::WrongType {
            field: "arguments".into(),
        })?;
    let schema = operation_schema(spec);
    let properties = schema["inputSchema"]["properties"]
        .as_object()
        .expect("schema properties");
    if let Some(field) = args.keys().find(|field| !properties.contains_key(*field)) {
        return Err(ValidationError::WrongType {
            field: field.clone(),
        }
        .into());
    }
    if let Some(family) = args.remove("family") {
        args.insert("subaction".into(), family);
    }
    args.insert("action".into(), json!(spec.action));
    if let Some(subaction) = spec.subaction {
        args.insert("subaction".into(), json!(subaction));
    }
    Ok(Value::Object(args))
}

fn operation_schema(spec: &ActionSpec) -> Value {
    let mut properties = Map::new();
    let mut required = Vec::new();
    let mut alternatives = Vec::new();
    let string =
        |description: &str| json!({"type":"string", "minLength":1, "description":description});
    let env_fallback = spec.action == "environment" && spec.id_label.is_some();
    let image_ref = spec.action == "image-update" && spec.subaction == Some("check");
    if spec.requires_env || env_fallback {
        properties.insert("envId".into(), string("Target Arcane environment ID."));
        if spec.requires_env {
            required.push("envId");
        }
    }
    if let Some(label) = spec.id_label {
        properties.insert("id".into(), string(&format!("Target {label} identifier.")));
        if !env_fallback && !image_ref {
            required.push("id");
        }
    }
    if env_fallback {
        alternatives.extend([json!({"required":["id"]}), json!({"required":["envId"]})]);
    }
    if image_ref {
        alternatives.extend([
            json!({"required":["id"]}),
            json!({"required":["params"],"properties":{"params":{"required":["imageRef"]}}}),
        ]);
    }
    if spec.action == "help" {
        properties.insert("family".into(), json!({"type":"string","enum":crate::actions::action_names(),"description":"Optional resource family whose operations should be listed."}));
    }
    let mut param_props = Map::new();
    let mut param_required = spec.required_params.to_vec();
    if image_ref {
        param_props.insert("imageRef".into(), string("Image reference instead of id."));
    }
    for field in spec.required_params {
        param_props.insert((*field).into(), string(parameter_description(field)));
    }
    if spec.destructive {
        param_props.insert("confirm".into(), json!({"type":"boolean","const":true,"description":"Explicitly confirm this operation only after the user authorizes it."}));
        param_required.push("confirm");
    }
    if spec.method == "GET" && !spec.path.is_empty() {
        let max_limit = if spec.action == "registry" && spec.subaction == Some("tags-list") {
            100
        } else {
            200
        };
        for key in ["start", "offset"] {
            param_props.insert(key.into(), json!({"type":"integer","minimum":0,"description":"Pagination offset (where supported)."}));
        }
        param_props.insert("limit".into(), json!({"type":"integer","minimum":1,"maximum":max_limit,"description":"Maximum number of items requested."}));
        for key in [
            "query",
            "sort_order",
            "search",
            "sort",
            "order",
            "path",
            "imageRef",
            "imageRefs",
            "repository",
            "label",
            "status",
            "inUse",
            "name",
            "updates",
            "archived",
            "tags",
            "type",
            "severity",
            "includeTotal",
            "groupBy",
            "mode",
            "projectId",
            "repositoryId",
            "autoSync",
        ] {
            param_props.entry(key.to_owned()).or_insert_with(|| json!({"type":["string","boolean","number"],"description":parameter_description(key)}));
        }
    }
    let accepts_body = spec.body != BodyMode::None;
    if accepts_body || !param_props.is_empty() {
        properties.insert("params".into(), json!({"type":"object","properties":param_props,"required":param_required,"additionalProperties":accepts_body,"description":"Operation-specific options and documented request body fields."}));
        if !param_required.is_empty() {
            required.push("params");
        }
    }
    let mut input = json!({"type":"object","properties":properties,"required":required,"additionalProperties":false});
    if !alternatives.is_empty() {
        input["anyOf"] = Value::Array(alternatives);
    }
    let write = spec.required_scope == Some(WRITE_SCOPE);
    // Scope is authorization metadata, not a guarantee about side effects.
    // Treat non-GET upstream operations conservatively even with a read scope.
    let read_only = !write && spec.method == "GET";
    let description = if spec.path.is_empty() {
        match spec.action {
            "help" => "List supported Arcane operations and their parameters.".to_owned(),
            "status" => "Inspect local bridge configuration and status.".to_owned(),
            "elicit_name" => "Demonstrate the MCP client elicitation flow.".to_owned(),
            "scaffold_intent" => "Prepare a side-effect-free scaffold planning handoff.".to_owned(),
            _ => format!(
                "Arcane {}. Uses the local service and authorization policy.",
                spec.key()
            ),
        }
    } else {
        format!(
            "Arcane {} — {} {}. {}",
            spec.key(),
            spec.method,
            spec.path,
            if spec.destructive {
                "Requires explicit user confirmation."
            } else if write {
                "Changes Arcane state; requires write permissions."
            } else {
                "Read-capable operation; uses the configured authorization policy."
            }
        )
    };
    json!({
        "name": operation_name(spec),
        "description": description,
        "inputSchema": input,
        "outputSchema": output_schema(spec),
        "annotations": {
            "readOnlyHint": read_only,
            "destructiveHint": !read_only,
            "idempotentHint": read_only,
            "openWorldHint": !spec.path.is_empty()
        }
    })
}

fn output_schema(spec: &ActionSpec) -> Value {
    let data = match spec.action {
        "status" => json!({
            "type":"object", "required":["status","server","upstream"],
            "additionalProperties":false,
            "properties":{"status":{"const":"ok"},"server":{"const":"rarcane"},"upstream":{"const":"arcane"}}
        }),
        "help" => json!({
            "type":"object", "required":["tool","summary","actions"],
            "additionalProperties":false,
            "properties":{"tool":{"const":"arcane"},"summary":{"type":"object","required":["tool","actions","usage"],"additionalProperties":false,"properties":{"tool":{"const":"arcane"},"actions":{"type":"array","items":{"type":"string"}},"usage":{"type":"string"}}},
                "actions":{"type":"array","items":{"type":"object",
                    "required":["action","subaction","transport","scope","destructive","requiresEnvId","requiresId","requiresParams","requiresV3"],
                    "additionalProperties":false,
                    "properties":{"action":{"type":"string"},"subaction":{"type":["string","null"]},
                        "transport":{"enum":["any","mcp-only"]},"scope":{"type":["string","null"]},
                        "destructive":{"type":"boolean"},"requiresEnvId":{"type":"boolean"},
                        "requiresId":{"type":["string","null"]},"requiresParams":{"type":"array","items":{"type":"string"}},
                        "requiresV3":{"type":"boolean"}}}}}
        }),
        "elicit_name" => json!({
            "type":"object","additionalProperties":false,
            "anyOf":[{"required":["greeting"]},{"required":["fallback_greeting"]}],
            "properties":{"greeting":{"type":"string"},"note":{"type":"string"},"name":{"type":"string"},
                "message":{"type":"string"},"hint":{"type":"string"},"fallback_greeting":{"type":"string"}}
        }),
        "scaffold_intent" => json!({
            "type":"object","required":["kind","schema_version"],
            "anyOf":[{"required":["status","message"]},
                {"required":["server_category","required_surfaces","project","upstream","runtime","mcp_primitives","deployment","plugins","publish_mcp","crawl_docs","handoff","policy"]}],
            "properties":{"kind":{"const":"rarcane_scaffold_intent"},"schema_version":{"const":1},
                "status":{"type":"string"},"message":{"type":"string"},
                "server_category":{"type":"string"},"required_surfaces":{"type":"array","items":{"type":"string"}},
                "project":{"type":"object"},"upstream":{"type":"object"},"runtime":{"type":"object"},
                "mcp_primitives":{"type":"array","items":{"type":"string"}},"deployment":{"type":"string"},
                "plugins":{"type":"array","items":{"type":"string"}},"publish_mcp":{"type":"boolean"},
                "crawl_docs":{"type":"object"},"handoff":{"type":"object"},"policy":{"type":"object"}}
        }),
        _ => json!({
            "type":["object","array","string","number","boolean","null"],
            "description":format!("Normalized Arcane response for {} {}. The upstream version determines its fields; no body is null; completed progress streams are arrays.", spec.method, spec.path)
        }),
    };
    json!({
        "type":"object","additionalProperties":false,
        "required":["operation","data","truncated"],
        "properties":{"operation":{"const":operation_name(spec)},
            "data":{"description":"Complete normalized result when truncated is false; null when the response budget was exceeded."},
            "truncated":{"type":"boolean"}},
        "oneOf":[{"properties":{"truncated":{"const":false},"data":data}},
            {"properties":{"truncated":{"const":true},"data":{"type":"null"}}}]
    })
}

fn parameter_description(field: &str) -> &'static str {
    match field {
        "backupId" => "Identifier of the selected backup.",
        "imageRef" => "Container image reference.",
        "imageRefs" => "Image references accepted by this operation.",
        "repository" => "Registry repository name.",
        "query" | "search" => "Search text for supported list operations.",
        "sort" => "Field to sort results by, where supported.",
        "sort_order" | "order" => "Sort direction, where supported.",
        "path" => "Resource-relative path accepted by this operation.",
        "label" => "Filter by resource label, where supported.",
        "status" => "Filter by resource state, where supported.",
        "inUse" => "Filter by whether the resource is in use, where supported.",
        "name" => "Resource name filter, where supported.",
        "updates" => "Filter by update availability, where supported.",
        "archived" => "Filter archived resources, where supported.",
        "tags" => "Resource tags filter, where supported.",
        "type" => "Resource type filter, where supported.",
        "severity" => "Finding severity filter, where supported.",
        "includeTotal" => "Request an aggregate result count, where supported.",
        "groupBy" => "Result grouping field, where supported.",
        "mode" => "Operation mode, where supported.",
        "projectId" => "Identifier of the selected Compose project.",
        "repositoryId" => "Identifier of the selected repository.",
        "autoSync" => "Filter by automatic synchronization setting, where supported.",
        _ => "Operation-specific parameter.",
    }
}

#[cfg(test)]
#[path = "schemas_tests.rs"]
mod tests;
