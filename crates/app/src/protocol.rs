//! Editor-facing MCP request types, shared by the native server and the web build.

use patachon_core::{Field, Id, NODES, live_edit::LiveEdit};
use serde_json::{Value, json};
use std::{num::NonZeroU16, path::PathBuf};
use tokio::sync::oneshot;
use tokio_util::sync::CancellationToken;

pub enum Command {
    ListNodeTypes,
    GetGraph,
    GetAppOptions,
    SetAppOptions(Value),
    Edit(LiveEdit),
    New,
    Save(PathBuf),
    Load(PathBuf),
    Undo {
        redo: bool,
    },
    Render {
        node: Option<Id>,
        size: u32,
        view: bool,
    },
    ExportCode {
        paths: Vec<PathBuf>,
        output_dir: PathBuf,
        size: u32,
    },
}

pub enum Reply {
    Json(Value),
    Image(Vec<u8>),
}

pub struct Request {
    pub name: String,
    pub command: Command,
    pub reply: oneshot::Sender<Result<Reply, String>>,
    pub shutdown: CancellationToken,
}

pub enum Status {
    Listening,
    ClientConnected,
    Stopped,
    Failed(String),
}

pub fn node_types() -> Value {
    json!({"node_types": NODES.iter().map(|node| {
        let mut params = serde_json::Map::new();
        for &(key, title, field) in node.fields {
            let mut schema = match field {
                Field::Number(_, min, max) => json!({"type":"number", "minimum":min, "maximum":max}),
                Field::Choice(_, values) => json!({"type":"string", "enum":values}),
                Field::Color(_) => vector(4, 0),
                Field::Color3(_) => vector(3, 0),
                Field::Vector3(_) => vector(3, -1),
                Field::Text(_) => json!({"type":"string"}),
                Field::Boolean(_) => json!({"type":"boolean"}),
            };
            schema["default"] = field.default_value();
            schema["title"] = json!(title);
            schema["description"] = json!(node.parameter_help(key));
            params.insert(key.into(), schema);
        }
        let mut inputs = json!(node.inputs);
        if node.kind == "layers" {
            inputs = json!(["layer_1"]);
            params.insert("opacity_N".into(), json!({"type":"number", "minimum":0, "maximum":1, "default":1, "description":"Replace N with an available layer number, e.g. opacity_1."}));
        }
        json!({"type":node.kind, "title":node.title, "category":node.category, "description":node.help(),
            "inputs":inputs, "outputs":node.outputs(), "params":params,
            "input_rule":(node.kind == "layers").then_some("Connect layer_1 first. The spare input is always one more than the highest connected layer number.")})
    }).collect::<Vec<_>>()})
}

fn vector(length: u8, min: i8) -> Value {
    json!({"type":"array", "minItems":length, "maxItems":length,
        "items":{"type":"number", "minimum":min, "maximum":1}})
}

pub fn url(port: NonZeroU16) -> String {
    format!("http://127.0.0.1:{port}/mcp")
}
