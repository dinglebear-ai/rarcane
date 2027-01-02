//! `ArcaneRmcpServer` — the `ServerHandler` implementation.
//!
//! This is the adapter between the rmcp crate and your application. It:
//!   - Advertises tools, resources, and prompts to MCP clients
//!   - Enforces auth scopes on every call
//!   - Delegates business logic to `tools.rs` → `app.rs` → `rarcane.rs`
//!
//! **Template**: rename `ArcaneRmcpServer`. Update action metadata in
//! `src/actions.rs` to keep schemas, scope rules, and dispatch in sync.

use std::{borrow::Cow, sync::Arc, time::Instant};

use lab_auth::AuthContext;
use rmcp::{
    ErrorData, RoleServer, ServerHandler,
    model::{
        CallToolRequestParams, CallToolResponse, CallToolResult, ContentBlock,
        GetPromptRequestParams, GetPromptResponse, Implementation, ListPromptsResult,
        ListResourcesResult, ListToolsResult, PaginatedRequestParams, ReadResourceRequestParams,
        ReadResourceResponse, ReadResourceResult, Resource, ResourceContents, ServerCapabilities,
        ServerConfig, Tool,
    },
    service::{Peer, RequestContext},
};
use serde_json::{Map, Value};

use crate::{
    actions::{ValidationError, is_known_action, spec_for},
    token_limit,
};

use crate::server::{AppState, AuthPolicy};

use super::{
    prompts,
    schemas::{normalize_tool_args, tool_definitions},
    tools::execute_tool,
};

// ── server ────────────────────────────────────────────────────────────────────

#[derive(Clone)]
pub struct ArcaneRmcpServer {
    state: AppState,
}

pub fn rmcp_server(state: AppState) -> ArcaneRmcpServer {
    ArcaneRmcpServer { state }
}

impl ServerHandler for ArcaneRmcpServer {
    // ── tools ─────────────────────────────────────────────────────────────────

    async fn list_tools(
        &self,
        _request: Option<PaginatedRequestParams>,
        context: RequestContext<RoleServer>,
    ) -> Result<ListToolsResult, ErrorData> {
        require_auth_context(&self.state, &context)?;
        let tools = rmcp_tool_definitions()?;
        tracing::debug!(tool_count = tools.len(), "MCP tools listed");
        Ok(ListToolsResult {
            tools,
            ..Default::default()
        })
    }

    async fn call_tool(
        &self,
        request: CallToolRequestParams,
        context: RequestContext<RoleServer>,
    ) -> Result<CallToolResponse, ErrorData> {
        let tool_name = request.name.to_string();

        let arguments = normalize_tool_args(
            &tool_name,
            request
                .arguments
                .map(Value::Object)
                .unwrap_or_else(|| Value::Object(Map::new())),
        )
        .map_err(|error| ErrorData::invalid_params(error.to_string(), None))?;

        // Extract action before scope check so a missing action returns the
        // more useful "action is required" validation error, not DENY_SCOPE.
        let action_opt: Option<String> = arguments
            .get("action")
            .and_then(Value::as_str)
            .map(ToOwned::to_owned);
        let subaction_opt: Option<String> = arguments
            .get("subaction")
            .and_then(Value::as_str)
            .map(ToOwned::to_owned);

        let auth = require_auth_context(&self.state, &context)?;
        if let Some(action_str) = action_opt.as_deref() {
            reject_unknown_action_before_scope(action_str)?;
            spec_for(action_str, subaction_opt.as_deref())
                .map_err(|error| ErrorData::invalid_params(error.to_string(), None))?;
        }
        // Only scope-check when a known action is present; dispatch_example will
        // return the validation error for a missing action below.
        if let (Some(auth), Some(action_str)) = (auth, action_opt.as_deref())
            && let Some(required_scope) = spec_for(action_str, subaction_opt.as_deref())
                .expect("validated action spec")
                .required_scope
        {
            check_scope(auth, required_scope, action_str)?;
        }

        let action: String = action_opt.unwrap_or_default();

        // Clone the peer so we can pass it to the tool dispatcher.
        // The peer is needed for elicitation (asking the client for user input).
        let peer: Peer<RoleServer> = context.peer.clone();

        let started = Instant::now();
        tracing::info!(tool = %tool_name, action = %action, "MCP tool execution started");

        match execute_tool(&self.state, "arcane", arguments, &peer).await {
            Ok(result) => {
                tracing::info!(
                    tool = %tool_name,
                    elapsed_ms = started.elapsed().as_millis(),
                    "MCP tool execution completed"
                );
                tool_result_from_json(&tool_name, result).map(Into::into)
            }
            Err(error) if crate::actions::is_validation_error(&error) => {
                tracing::warn!(
                    tool = %tool_name,
                    elapsed_ms = started.elapsed().as_millis(),
                    "MCP tool rejected invalid params"
                );
                Err(ErrorData::invalid_params(error.to_string(), None))
            }
            Err(error) => {
                tracing::error!(
                    tool = %tool_name,
                    elapsed_ms = started.elapsed().as_millis(),
                    error = %error,
                    "MCP tool execution failed"
                );
                Err(ErrorData::internal_error(
                    internal_tool_error_message(&action),
                    None,
                ))
            }
        }
    }

    // ── resources ─────────────────────────────────────────────────────────────

    async fn list_resources(
        &self,
        _request: Option<PaginatedRequestParams>,
        context: RequestContext<RoleServer>,
    ) -> Result<ListResourcesResult, ErrorData> {
        require_auth_context(&self.state, &context)?;
        Ok(ListResourcesResult {
            resources: vec![schema_resource()],
            ..Default::default()
        })
    }

    async fn read_resource(
        &self,
        request: ReadResourceRequestParams,
        context: RequestContext<RoleServer>,
    ) -> Result<ReadResourceResponse, ErrorData> {
        require_auth_context(&self.state, &context)?;
        if request.uri != SCHEMA_RESOURCE_URI {
            return Err(ErrorData::invalid_params(
                format!("unknown resource: {}", request.uri),
                None,
            ));
        }
        let schema = tool_definitions();
        let text = serde_json::to_string_pretty(&schema)
            .map_err(|e| ErrorData::internal_error(format!("serialization error: {e}"), None))?;
        Ok(ReadResourceResult::new(vec![
            ResourceContents::text(text, SCHEMA_RESOURCE_URI).with_mime_type("application/json"),
        ])
        .into())
    }

    // ── prompts ───────────────────────────────────────────────────────────────

    async fn list_prompts(
        &self,
        _request: Option<PaginatedRequestParams>,
        context: RequestContext<RoleServer>,
    ) -> Result<ListPromptsResult, ErrorData> {
        require_auth_context(&self.state, &context)?;
        Ok(prompts::list_prompts())
    }

    async fn get_prompt(
        &self,
        request: GetPromptRequestParams,
        context: RequestContext<RoleServer>,
    ) -> Result<GetPromptResponse, ErrorData> {
        require_auth_context(&self.state, &context)?;
        prompts::get_prompt(request)
            .map(Into::into)
            .map_err(|e| ErrorData::invalid_params(e.to_string(), None))
    }

    // ── server info ───────────────────────────────────────────────────────────

    fn get_info(&self) -> ServerConfig {
        ServerConfig::new(
            ServerCapabilities::builder()
                .enable_tools()
                .enable_resources()
                .enable_prompts()
                .build(),
        )
        .with_server_info(
            Implementation::new(
                self.state.config.server_name.clone(),
                env!("CARGO_PKG_VERSION"),
            )
            .with_title("Arcane RMCP")
            .with_description(env!("CARGO_PKG_DESCRIPTION"))
            .with_website_url(env!("CARGO_PKG_HOMEPAGE")),
        )
        .with_instructions(
            concat!(
                "Use named arcane_* tools; start with arcane_status, arcane_environment_list, or arcane_help. ",
                "Read tools/list or rarcane://schema/mcp-tool for each operation's inputs. ",
                "Use the configured Arcane environment and exact resource IDs; check the target before requesting writes. ",
                "Scoped HTTP grants rarcane:read for reads and rarcane:write for mutations; upstream Arcane permissions also apply. ",
                "Destructive actions require params.confirm=true after explicit user authorization by default. ",
                "Supports stdio and Streamable HTTP, with Arcane 3.6 routing by default and explicit legacy API mode. ",
                "The tool catalog is finite: use only supported operations; do not put API credentials in tool arguments.",
            ),
        )
    }
}

// ── resource definitions ──────────────────────────────────────────────────────

/// URI for the schema resource. **Template**: change `rarcane` to your service name.
const SCHEMA_RESOURCE_URI: &str = "rarcane://schema/mcp-tool";

fn schema_resource() -> Resource {
    Resource::new(SCHEMA_RESOURCE_URI, "rarcane tool schema")
        .with_description("JSON schemas for the individual rarcane MCP operations")
        .with_mime_type("application/json")
}

// ── tool definition conversion ────────────────────────────────────────────────

fn rmcp_tool_definitions() -> Result<Vec<Tool>, ErrorData> {
    tool_definitions()
        .iter()
        .cloned()
        .map(rmcp_tool_from_json)
        .collect()
}

fn rmcp_tool_from_json(value: Value) -> Result<Tool, ErrorData> {
    let name = value
        .get("name")
        .and_then(Value::as_str)
        .ok_or_else(|| ErrorData::internal_error("tool definition missing name", None))?;
    let description = value
        .get("description")
        .and_then(Value::as_str)
        .map(|d| Cow::Owned(d.to_string()));
    let input_schema = value
        .get("inputSchema")
        .and_then(Value::as_object)
        .cloned()
        .ok_or_else(|| ErrorData::internal_error("tool definition missing inputSchema", None))?;
    let mut tool = Tool::new_with_raw(
        Cow::Owned(name.to_string()),
        description,
        Arc::new(input_schema),
    );
    tool.output_schema = value
        .get("outputSchema")
        .and_then(Value::as_object)
        .cloned()
        .map(Arc::new);
    tool.annotations = value
        .get("annotations")
        .cloned()
        .map(serde_json::from_value)
        .transpose()
        .map_err(|e| ErrorData::internal_error(format!("invalid tool annotations: {e}"), None))?;
    Ok(tool)
}

fn tool_result_from_json(operation: &str, value: Value) -> Result<CallToolResult, ErrorData> {
    // Legacy text format and original cap are preserved. For named tools, expose
    // a separate structured object without bypassing the same size budget.
    let text = serde_json::to_string(&value)
        .map_err(|e| ErrorData::internal_error(format!("serialization error: {e}"), None))?;
    let mut result = CallToolResult::success(vec![ContentBlock::text(
        token_limit::truncate_if_needed(&text),
    )]);
    if operation != "arcane" {
        let complete = serde_json::json!({"operation":operation,"data":value,"truncated":false});
        let encoded = serde_json::to_vec(&complete)
            .map_err(|e| ErrorData::internal_error(format!("serialization error: {e}"), None))?;
        result.structured_content = Some(if encoded.len() <= token_limit::MAX_RESPONSE_BYTES {
            complete
        } else {
            serde_json::json!({"operation":operation,"data":null,"truncated":true})
        });
    }
    Ok(result)
}

fn reject_unknown_action_before_scope(action: &str) -> Result<(), ErrorData> {
    if is_known_action(action) {
        return Ok(());
    }
    Err(ErrorData::invalid_params(
        ValidationError::UnknownAction {
            action: action.to_owned(),
        }
        .to_string(),
        None,
    ))
}

fn internal_tool_error_message(action: &str) -> String {
    format!("tool execution failed: kind=execution_error action='{action}'")
}

// ── auth helpers ──────────────────────────────────────────────────────────────

fn require_auth_context<'a>(
    state: &AppState,
    ctx: &'a RequestContext<RoleServer>,
) -> Result<Option<&'a AuthContext>, ErrorData> {
    match &state.auth_policy {
        AuthPolicy::LoopbackDev | AuthPolicy::TrustedGatewayUnscoped => Ok(None),
        AuthPolicy::Mounted { .. } => {
            let parts = ctx
                .extensions
                .get::<axum::http::request::Parts>()
                .ok_or_else(|| {
                    tracing::error!(
                        "rmcp HTTP Parts extension absent — middleware ordering may be broken"
                    );
                    ErrorData::invalid_request("forbidden: missing http context", None)
                })?;
            let auth = parts.extensions.get::<AuthContext>().ok_or_else(|| {
                tracing::warn!("AuthContext absent — AuthLayer may not be mounted");
                ErrorData::invalid_request("forbidden: missing auth context", None)
            })?;
            Ok(Some(auth))
        }
    }
}

fn check_scope(auth: &AuthContext, required_scope: &str, action: &str) -> Result<(), ErrorData> {
    if scope_satisfied(&auth.scopes, required_scope) {
        return Ok(());
    }
    tracing::warn!(
        subject = %auth.sub,
        action = %action,
        required_scope = %required_scope,
        "MCP tool denied: insufficient scope"
    );
    Err(ErrorData::invalid_request(
        format!("forbidden: requires scope: {required_scope}"),
        None,
    ))
}

fn scope_satisfied(token_scopes: &[String], required: &str) -> bool {
    crate::actions::scopes_satisfy(token_scopes, required)
}

#[cfg(test)]
#[path = "rmcp_server_tests.rs"]
mod tests;
