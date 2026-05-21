use crate::account_manager;
use async_trait::async_trait;
use rust_mcp_schema::schema_utils::CallToolError;
use rust_mcp_schema::{
    CallToolRequestParams, CallToolResult, Implementation,
    InitializeResult, ProtocolVersion, ServerCapabilities, ServerCapabilitiesTools, Tool,
    ListToolsResult, RpcError, PaginatedRequestParams, ToolInputSchema,
};
use rust_mcp_sdk::{
    mcp_server::{server_runtime, ServerHandler, ToMcpServerHandler, McpServerOptions},
    McpServer,
};
use rust_mcp_transport::StdioTransport;
use rust_mcp_transport::TransportOptions;
use std::sync::Arc;
use std::collections::BTreeMap;
use serde_json::{Map, Value};

#[derive(Default)]
struct AccountSwitcherHandler;

#[async_trait]
impl ServerHandler for AccountSwitcherHandler {
    async fn handle_list_tools_request(
        &self,
        _params: Option<PaginatedRequestParams>,
        _runtime: Arc<dyn McpServer>,
    ) -> Result<ListToolsResult, RpcError> {
        Ok(ListToolsResult {
            tools: vec![
                Tool {
                    name: "list_accounts".to_string(),
                    description: Some("List all saved Gemini accounts".to_string()),
                    input_schema: ToolInputSchema::new(
                        vec![],
                        Some(BTreeMap::new()),
                        Some("object".to_string())
                    ),
                    output_schema: None,
                    annotations: None,
                    execution: None,
                    icons: vec![],
                    meta: None,
                    title: None,
                },
                Tool {
                    name: "save_account".to_string(),
                    description: Some("Save the current Gemini account credentials with a name".to_string()),
                    input_schema: ToolInputSchema::new(
                        vec!["name".to_string()],
                        Some({
                            let mut props = BTreeMap::new();
                            let mut name_prop = Map::new();
                            name_prop.insert("type".to_string(), Value::String("string".to_string()));
                            props.insert("name".to_string(), name_prop);
                            props
                        }),
                        Some("object".to_string())
                    ),
                    output_schema: None,
                    annotations: None,
                    execution: None,
                    icons: vec![],
                    meta: None,
                    title: None,
                },
                Tool {
                    name: "switch_account".to_string(),
                    description: Some("Switch to a saved Gemini account".to_string()),
                    input_schema: ToolInputSchema::new(
                        vec!["name".to_string()],
                        Some({
                            let mut props = BTreeMap::new();
                            let mut name_prop = Map::new();
                            name_prop.insert("type".to_string(), Value::String("string".to_string()));
                            props.insert("name".to_string(), name_prop);
                            props
                        }),
                        Some("object".to_string())
                    ),
                    output_schema: None,
                    annotations: None,
                    execution: None,
                    icons: vec![],
                    meta: None,
                    title: None,
                },
                Tool {
                    name: "delete_account".to_string(),
                    description: Some("Delete a saved Gemini account".to_string()),
                    input_schema: ToolInputSchema::new(
                        vec!["name".to_string()],
                        Some({
                            let mut props = BTreeMap::new();
                            let mut name_prop = Map::new();
                            name_prop.insert("type".to_string(), Value::String("string".to_string()));
                            props.insert("name".to_string(), name_prop);
                            props
                        }),
                        Some("object".to_string())
                    ),
                    output_schema: None,
                    annotations: None,
                    execution: None,
                    icons: vec![],
                    meta: None,
                    title: None,
                },
            ],
            next_cursor: None,
            meta: None,
        })
    }

    async fn handle_call_tool_request(
        &self,
        params: CallToolRequestParams,
        _runtime: Arc<dyn McpServer>,
    ) -> Result<CallToolResult, CallToolError> {
        match params.name.as_str() {
            "list_accounts" => {
                let accounts = account_manager::list().map_err(|e| CallToolError::from_message(e.to_string()))?;
                let text = if accounts.is_empty() {
                    "No accounts saved yet.".to_string()
                } else {
                    format!("Saved accounts:\n- {}", accounts.join("\n- "))
                };
                Ok(CallToolResult::text_content(vec![text.into()]))
            }
            "save_account" => {
                let name = params
                    .arguments
                    .and_then(|a| a.get("name").and_then(|v| v.as_str().map(|s| s.to_string())))
                    .ok_or_else(|| CallToolError::invalid_arguments("save_account", Some("Missing 'name' argument".to_string())))?;
                account_manager::save(&name).map_err(|e| CallToolError::from_message(e.to_string()))?;
                Ok(CallToolResult::text_content(vec![format!(
                    "Successfully saved account '{}'",
                    name
                ).into()]))
            }
            "switch_account" => {
                let name = params
                    .arguments
                    .and_then(|a| a.get("name").and_then(|v| v.as_str().map(|s| s.to_string())))
                    .ok_or_else(|| CallToolError::invalid_arguments("switch_account", Some("Missing 'name' argument".to_string())))?;
                account_manager::switch(&name).map_err(|e| CallToolError::from_message(e.to_string()))?;
                Ok(CallToolResult::text_content(vec![format!(
                    "Successfully switched to account '{}'",
                    name
                ).into()]))
            }
            "delete_account" => {
                let name = params
                    .arguments
                    .and_then(|a| a.get("name").and_then(|v| v.as_str().map(|s| s.to_string())))
                    .ok_or_else(|| CallToolError::invalid_arguments("delete_account", Some("Missing 'name' argument".to_string())))?;
                account_manager::delete(&name).map_err(|e| CallToolError::from_message(e.to_string()))?;
                Ok(CallToolResult::text_content(vec![format!(
                    "Successfully deleted account '{}'",
                    name
                ).into()]))
            }
            _ => Err(CallToolError::unknown_tool(params.name)),
        }
    }
}

pub async fn run() -> anyhow::Result<()> {
    let server_info = InitializeResult {
        server_info: Implementation {
            name: "gemini-account-switcher".into(),
            version: env!("CARGO_PKG_VERSION").into(),
            title: Some("Gemini Account Switcher".into()),
            description: Some("MCP server for switching Gemini accounts".into()),
            icons: vec![],
            website_url: None,
        },
        capabilities: ServerCapabilities {
            tools: Some(ServerCapabilitiesTools { list_changed: None }),
            ..Default::default()
        },
        protocol_version: ProtocolVersion::V2025_11_25.into(),
        instructions: Some("Use these tools to manage Gemini accounts.".into()),
        meta: None,
    };

    let transport = StdioTransport::new(TransportOptions::default())
        .map_err(|e| anyhow::anyhow!("Failed to initialize transport: {}", e))?;
    
    let handler = AccountSwitcherHandler::default().to_mcp_server_handler();
    
    let options = McpServerOptions {
        server_details: server_info,
        transport,
        handler,
        task_store: None,
        client_task_store: None,
        message_observer: None,
    };
    
    let server = server_runtime::create_server(options);

    server.start().await.map_err(|e| anyhow::anyhow!("Server error: {:?}", e))?;

    Ok(())
}
