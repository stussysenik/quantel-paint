use crate::engine::{Brush, StrokeSampler};
use crate::io::save_canvas_png;
use crate::renderer::{GpuContext, canvas::Canvas};
use super::tools::{ToolCall, ToolContent, ToolResult, tool_definitions};
use serde::{Deserialize, Serialize};
use serde_json::json;
use std::io::{BufRead, Write};
use tracing::{info, warn, error};

#[derive(Debug, Deserialize)]
struct JsonRpcRequest {
    #[allow(dead_code)]
    jsonrpc: String,
    #[serde(default)]
    id: Option<serde_json::Value>,
    method: String,
    #[serde(default)]
    params: Option<serde_json::Value>,
}

#[derive(Debug, Serialize)]
struct JsonRpcResponse {
    jsonrpc: String,
    id: Option<serde_json::Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    result: Option<serde_json::Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    error: Option<JsonRpcError>,
}

#[derive(Debug, Serialize)]
struct JsonRpcError {
    code: i32,
    message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    data: Option<serde_json::Value>,
}

struct ServerState {
    brush: Brush,
    canvas: Canvas,
    gpu: GpuContext,
}

pub async fn run_mcp_server() {
    info!("Starting QPaint MCP server (headless)");

    let gpu = GpuContext::new().await;
    let canvas = Canvas::new(&gpu.device, 2048, 2048);
    canvas.clear(&gpu.queue, [26, 26, 29, 255]);

    let mut state = ServerState {
        brush: Brush::default(),
        canvas,
        gpu,
    };

    let stdin = std::io::stdin();
    let mut stdout = std::io::stdout();

    for line in stdin.lock().lines() {
        let line = match line {
            Ok(l) => l,
            Err(e) => {
                error!("stdin error: {}", e);
                break;
            }
        };

        if line.trim().is_empty() {
            continue;
        }

        let req: JsonRpcRequest = match serde_json::from_str(&line) {
            Ok(r) => r,
            Err(e) => {
                let resp = JsonRpcResponse {
                    jsonrpc: "2.0".into(),
                    id: None,
                    result: None,
                    error: Some(JsonRpcError {
                        code: -32700,
                        message: format!("Parse error: {}", e),
                        data: None,
                    }),
                };
                write_response(&mut stdout, &resp);
                continue;
            }
        };

        let resp = handle_request(&mut state, req).await;
        if let Some(r) = resp {
            write_response(&mut stdout, &r);
        }
    }
}

fn write_response(stdout: &mut std::io::Stdout, resp: &JsonRpcResponse) {
    let json = serde_json::to_string(resp).unwrap();
    writeln!(stdout, "{}", json).unwrap();
    stdout.flush().unwrap();
}

async fn handle_request(state: &mut ServerState, req: JsonRpcRequest) -> Option<JsonRpcResponse> {
    match req.method.as_str() {
        "initialize" => {
            info!("MCP initialize received");
            Some(JsonRpcResponse {
                jsonrpc: "2.0".into(),
                id: req.id,
                result: Some(json!({
                    "protocolVersion": "2024-11-05",
                    "capabilities": {
                        "tools": {}
                    },
                    "serverInfo": {
                        "name": "qpaint-mcp",
                        "version": "0.1.0"
                    }
                })),
                error: None,
            })
        }
        "initialized" => {
            // notification, no response
            None
        }
        "tools/list" => {
            let defs = tool_definitions();
            Some(JsonRpcResponse {
                jsonrpc: "2.0".into(),
                id: req.id,
                result: Some(json!({ "tools": defs })),
                error: None,
            })
        }
        "tools/call" => {
            let params = req.params.unwrap_or_else(|| json!({}));
            let call: ToolCall = match serde_json::from_value(params) {
                Ok(c) => c,
                Err(e) => {
                    return Some(JsonRpcResponse {
                        jsonrpc: "2.0".into(),
                        id: req.id,
                        result: None,
                        error: Some(JsonRpcError {
                            code: -32602,
                            message: format!("Invalid params: {}", e),
                            data: None,
                        }),
                    });
                }
            };
            let result = execute_tool(state, call).await;
            Some(JsonRpcResponse {
                jsonrpc: "2.0".into(),
                id: req.id,
                result: Some(serde_json::to_value(result).unwrap()),
                error: None,
            })
        }
        _ => {
            warn!("Unknown MCP method: {}", req.method);
            Some(JsonRpcResponse {
                jsonrpc: "2.0".into(),
                id: req.id,
                result: None,
                error: Some(JsonRpcError {
                    code: -32601,
                    message: format!("Method not found: {}", req.method),
                    data: None,
                }),
            })
        }
    }
}

async fn execute_tool(state: &mut ServerState, call: ToolCall) -> ToolResult {
    match call.name.as_str() {
        "clear_canvas" => {
            state.canvas.clear(&state.gpu.queue, [26, 26, 29, 255]);
            ToolResult {
                content: vec![ToolContent::Text { text: "Canvas cleared.".into() }],
                is_error: None,
            }
        }
        "set_brush" => {
            if let Some(hex) = call.arguments.get("color_hex").and_then(|v| v.as_str()) {
                if let Ok(c) = parse_hex_color(hex) {
                    state.brush.color = c;
                }
            }
            if let Some(v) = call.arguments.get("size").and_then(|v| v.as_f64()) {
                state.brush.size = v as f32;
            }
            if let Some(v) = call.arguments.get("hardness").and_then(|v| v.as_f64()) {
                state.brush.hardness = v.clamp(0.0, 1.0) as f32;
            }
            if let Some(v) = call.arguments.get("opacity").and_then(|v| v.as_f64()) {
                state.brush.opacity = v.clamp(0.0, 1.0) as f32;
            }
            ToolResult {
                content: vec![ToolContent::Text { text: format!("Brush updated: {:?}", state.brush) }],
                is_error: None,
            }
        }
        "paint_stroke" => {
            let points = match call.arguments.get("points") {
                Some(serde_json::Value::Array(arr)) => arr,
                _ => {
                    return ToolResult {
                        content: vec![ToolContent::Text { text: "Missing 'points' array.".into() }],
                        is_error: Some(true),
                    };
                }
            };

            let mut prev: Option<(f32, f32, f32)> = None;
            for pt in points {
                let x = pt.get("x").and_then(|v| v.as_f64()).unwrap_or(0.0) as f32;
                let y = pt.get("y").and_then(|v| v.as_f64()).unwrap_or(0.0) as f32;
                let stamps = StrokeSampler::sample_stroke(prev, (x, y, 1.0), &state.brush);
                for stamp in stamps {
                    let uniforms = crate::renderer::canvas::BrushUniforms {
                        center: [stamp.x, stamp.y],
                        radius: stamp.size,
                        hardness: state.brush.hardness,
                        opacity: stamp.opacity,
                        color: state.brush.to_wgsl_color(),
                        _pad: [0.0; 4],
                    };
                    state.canvas.dispatch_stamp(&state.gpu.device, &state.gpu.queue, uniforms);
                }
                prev = Some((x, y, 1.0));
            }

            ToolResult {
                content: vec![ToolContent::Text { text: format!("Painted stroke with {} points.", points.len()) }],
                is_error: None,
            }
        }
        "export_png" => {
            let path_str = call.arguments.get("path").and_then(|v| v.as_str()).unwrap_or("qpaint_export.png");
            let path = std::path::PathBuf::from(path_str);
            match save_canvas_png(
                &state.gpu.device,
                &state.gpu.queue,
                &state.canvas.texture,
                state.canvas.size.0,
                state.canvas.size.1,
                &path,
            ) {
                Ok(_) => ToolResult {
                    content: vec![ToolContent::Text { text: format!("Exported PNG to {:?}", path) }],
                    is_error: None,
                },
                Err(e) => ToolResult {
                    content: vec![ToolContent::Text { text: format!("Export failed: {}", e) }],
                    is_error: Some(true),
                },
            }
        }
        "get_canvas_info" => {
            let info = json!({
                "width": state.canvas.size.0,
                "height": state.canvas.size.1,
                "brush": {
                    "color_hex": format!("#{:02x}{:02x}{:02x}", state.brush.color.r(), state.brush.color.g(), state.brush.color.b()),
                    "size": state.brush.size,
                    "hardness": state.brush.hardness,
                    "opacity": state.brush.opacity,
                }
            });
            ToolResult {
                content: vec![ToolContent::Text { text: info.to_string() }],
                is_error: None,
            }
        }
        _ => ToolResult {
            content: vec![ToolContent::Text { text: format!("Unknown tool: {}", call.name) }],
            is_error: Some(true),
        },
    }
}

fn parse_hex_color(hex: &str) -> Result<egui::Color32, String> {
    let hex = hex.trim_start_matches('#');
    if hex.len() != 6 {
        return Err("Expected #RRGGBB".into());
    }
    let r = u8::from_str_radix(&hex[0..2], 16).map_err(|e| e.to_string())?;
    let g = u8::from_str_radix(&hex[2..4], 16).map_err(|e| e.to_string())?;
    let b = u8::from_str_radix(&hex[4..6], 16).map_err(|e| e.to_string())?;
    Ok(egui::Color32::from_rgb(r, g, b))
}
