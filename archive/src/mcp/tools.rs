use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize)]
pub struct Tool {
    pub name: String,
    pub description: String,
    pub input_schema: serde_json::Value,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolCall {
    pub name: String,
    pub arguments: serde_json::Value,
}

#[derive(Debug, Clone, Serialize)]
pub struct ToolResult {
    pub content: Vec<ToolContent>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_error: Option<bool>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(tag = "type")]
pub enum ToolContent {
    #[serde(rename = "text")]
    Text { text: String },
    #[allow(dead_code)]
    #[serde(rename = "image")]
    Image { data: String, mime_type: String },
}

pub fn tool_definitions() -> Vec<Tool> {
    vec![
        Tool {
            name: "clear_canvas".into(),
            description: "Clear the canvas to the default background color.".into(),
            input_schema: serde_json::json!({
                "type": "object",
                "properties": {},
                "required": []
            }),
        },
        Tool {
            name: "set_brush".into(),
            description: "Configure the active brush color, size, hardness, and opacity.".into(),
            input_schema: serde_json::json!({
                "type": "object",
                "properties": {
                    "color_hex": { "type": "string", "description": "RGB hex color, e.g. #00d4ff" },
                    "size": { "type": "number", "description": "Brush radius in pixels" },
                    "hardness": { "type": "number", "description": "Edge hardness 0.0..1.0" },
                    "opacity": { "type": "number", "description": "Opacity 0.0..1.0" }
                },
                "required": []
            }),
        },
        Tool {
            name: "paint_stroke".into(),
            description: "Paint a stroke by providing a list of (x, y) points.".into(),
            input_schema: serde_json::json!({
                "type": "object",
                "properties": {
                    "points": {
                        "type": "array",
                        "items": {
                            "type": "object",
                            "properties": {
                                "x": { "type": "number" },
                                "y": { "type": "number" }
                            },
                            "required": ["x", "y"]
                        }
                    }
                },
                "required": ["points"]
            }),
        },
        Tool {
            name: "export_png".into(),
            description: "Export the current canvas to a PNG file.".into(),
            input_schema: serde_json::json!({
                "type": "object",
                "properties": {
                    "path": { "type": "string", "description": "Absolute or relative file path" }
                },
                "required": ["path"]
            }),
        },
        Tool {
            name: "get_canvas_info".into(),
            description: "Get canvas dimensions and current brush state.".into(),
            input_schema: serde_json::json!({
                "type": "object",
                "properties": {},
                "required": []
            }),
        },
    ]
}
