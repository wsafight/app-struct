use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::io::{self, BufRead, Write};
use std::path::Path;
use std::process::ExitCode;

mod definitions;
mod tools;

const PROTOCOL_VERSION: &str = "2024-11-05";
const SERVER_NAME: &str = "appstruct";
const AGENT_GUIDE: &str = include_str!("../templates/common/AGENTS.md");

#[derive(Debug, Deserialize)]
struct JsonRpcRequest {
    jsonrpc: Option<String>,
    id: Option<Value>,
    method: String,
    #[serde(default)]
    params: Value,
}

#[derive(Debug, Serialize)]
pub(super) struct JsonRpcResponse {
    jsonrpc: &'static str,
    id: Value,
    #[serde(skip_serializing_if = "Option::is_none")]
    result: Option<Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    error: Option<JsonRpcError>,
}

#[derive(Debug, Serialize)]
struct JsonRpcError {
    code: i64,
    message: String,
}

pub(crate) fn run(default_project: Option<&Path>) -> ExitCode {
    let stdin = io::stdin();
    let stdout = io::stdout();
    let mut reader = stdin.lock();
    let mut writer = stdout.lock();
    match serve_stdio(&mut reader, &mut writer, default_project) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            let _ = writeln!(io::stderr(), "appstruct mcp error: {error}");
            ExitCode::from(1)
        }
    }
}

fn serve_stdio<R: BufRead, W: Write>(
    reader: &mut R,
    writer: &mut W,
    default_project: Option<&Path>,
) -> io::Result<()> {
    let mut line = String::new();
    loop {
        line.clear();
        let bytes = reader.read_line(&mut line)?;
        if bytes == 0 {
            break;
        }
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let response = match serde_json::from_str::<JsonRpcRequest>(trimmed) {
            Ok(request) => handle_request(&request, default_project),
            Err(error) => Some(error_response(
                Value::Null,
                -32700,
                format!("parse error: {error}"),
            )),
        };
        if let Some(response) = response {
            serde_json::to_writer(&mut *writer, &response)?;
            writer.write_all(b"\n")?;
            writer.flush()?;
        }
    }
    Ok(())
}

fn handle_request(
    request: &JsonRpcRequest,
    default_project: Option<&Path>,
) -> Option<JsonRpcResponse> {
    // JSON-RPC notifications omit `id` and must not receive a response.
    let id = request.id.clone()?;
    if let Some(version) = request.jsonrpc.as_deref()
        && version != "2.0"
    {
        return Some(error_response(
            id,
            -32600,
            format!("unsupported jsonrpc version: {version}"),
        ));
    }
    let response = match request.method.as_str() {
        "initialize" => ok_response(
            id,
            json!({
                "protocolVersion": PROTOCOL_VERSION,
                "capabilities": {
                    "tools": { "listChanged": false },
                    "resources": { "subscribe": false, "listChanged": false }
                },
                "serverInfo": {
                    "name": SERVER_NAME,
                    "version": env!("CARGO_PKG_VERSION")
                }
            }),
        ),
        "ping" => ok_response(id, json!({})),
        "tools/list" => ok_response(id, json!({ "tools": definitions::tool_definitions() })),
        "tools/call" => tools::handle_tool_call(id, &request.params, default_project),
        "resources/list" => ok_response(id, json!({ "resources": resource_definitions() })),
        "resources/read" => handle_resource_read(id, &request.params),
        method => error_response(id, -32601, format!("method not found: {method}")),
    };
    Some(response)
}

pub(super) fn ok_response(id: Value, result: Value) -> JsonRpcResponse {
    JsonRpcResponse {
        jsonrpc: "2.0",
        id,
        result: Some(result),
        error: None,
    }
}

pub(super) fn error_response(id: Value, code: i64, message: String) -> JsonRpcResponse {
    JsonRpcResponse {
        jsonrpc: "2.0",
        id,
        result: None,
        error: Some(JsonRpcError { code, message }),
    }
}

fn resource_definitions() -> Value {
    json!([
        {
            "uri": "appstruct://schema/app-spec",
            "name": "AppStruct App Spec JSON Schema",
            "description": "Draft 2020-12 JSON Schema for appstruct.yaml and spec/*.yaml.",
            "mimeType": "application/json"
        },
        {
            "uri": "appstruct://guide/agent",
            "name": "AppStruct AI Agent Guide",
            "description": "Ownership boundaries, verification loop, and security invariants for AI coding agents.",
            "mimeType": "text/markdown"
        }
    ])
}

fn handle_resource_read(id: Value, params: &Value) -> JsonRpcResponse {
    let Some(uri) = params.get("uri").and_then(Value::as_str) else {
        return error_response(id, -32602, "missing required parameter: uri".to_owned());
    };
    match uri {
        "appstruct://schema/app-spec" => ok_response(
            id,
            json!({
                "contents": [{
                    "uri": uri,
                    "mimeType": "application/json",
                    "text": appstruct_compiler::APP_SPEC_SCHEMA
                }]
            }),
        ),
        "appstruct://guide/agent" => ok_response(
            id,
            json!({
                "contents": [{
                    "uri": uri,
                    "mimeType": "text/markdown",
                    "text": AGENT_GUIDE
                }]
            }),
        ),
        other => error_response(id, -32602, format!("unknown resource uri: {other}")),
    }
}

#[cfg(test)]
mod tests;
