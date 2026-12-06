use base64::{Engine, engine::general_purpose::STANDARD};
use patachon_core::{Field, Id, NODES, Params, Port, Revision, live_edit::LiveEdit};
use rmcp::{
    ErrorData, RoleServer, ServerHandler,
    model::{
        CallToolRequestParams, CallToolResponse, CallToolResult, ContentBlock, ListToolsResult,
        PaginatedRequestParams, ServerCapabilities, ServerConfig, Tool,
    },
    schemars::{self, JsonSchema},
    service::{NotificationContext, RequestContext},
    transport::streamable_http_server::{
        StreamableHttpServerConfig, StreamableHttpService, session::local::LocalSessionManager,
    },
};
use serde::Deserialize;
use serde_json::{Value, json};
use std::{num::NonZeroU16, path::PathBuf, sync::Arc, time::Duration};
use tokio::sync::{Semaphore, oneshot};
use tokio_util::sync::CancellationToken;
use winit::event_loop::EventLoopProxy;

use crate::Event;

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

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct Empty {}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct Create {
    #[serde(rename = "type")]
    #[schemars(description = "Exact built-in type from list_node_types, or published")]
    kind: String,
    #[schemars(
        description = "Published revision from get_graph; required only for type published"
    )]
    revision: Option<PublishedRevision>,
    #[schemars(
        description = "[x, y] in graph coordinates; omit to arrange the graph automatically"
    )]
    position: Option<[f32; 2]>,
    #[serde(default)]
    #[schemars(description = "Initial parameter overrides keyed by the exact registry names")]
    params: Params,
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct PublishedRevision {
    id: Id,
    revision: u32,
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct CreateNote {
    #[schemars(description = "Top-left [x, y] in graph coordinates")]
    position: [f32; 2],
    #[schemars(description = "Optional [width, height]; default [420, 260], minimum [120, 72]")]
    size: Option<[f32; 2]>,
    #[serde(default)]
    #[schemars(description = "Markdown to display inside the annotation (up to 64 KiB)")]
    markdown: String,
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct NodeId {
    #[schemars(description = "Numeric node ID in the root graph")]
    id: Id,
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct SetParams {
    id: Id,
    #[schemars(
        description = "Parameter names and JSON values to set atomically; see list_node_types"
    )]
    params: Params,
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct Socket {
    node: Id,
    #[schemars(description = "Exact port name from list_node_types or get_graph")]
    port: String,
}

impl From<Socket> for Port {
    fn from(socket: Socket) -> Self {
        Self::new(socket.node, socket.port)
    }
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct Link {
    source: Socket,
    destination: Socket,
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct Group {
    ids: std::collections::BTreeSet<Id>,
    name: Option<String>,
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct Publish {
    name: String,
    #[serde(default)]
    #[schemars(
        description = "Nested group IDs from the root to a group. Omit to publish the root material."
    )]
    group_path: Vec<Id>,
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct FilePath {
    #[schemars(
        description = "Local material JSON path; relative paths resolve from the current material directory"
    )]
    path: PathBuf,
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct RenderArgs {
    #[schemars(description = "Root node ID. Omit to render the designated material output.")]
    node: Option<Id>,
    #[schemars(
        range(min = 16, max = 4096),
        description = "PNG size in pixels; square side for node/material images, longest edge for aspect-preserving view captures; default 256"
    )]
    size: Option<u32>,
    #[serde(default)]
    #[schemars(
        description = "Capture the 3D preview with displacement, lighting and shadows instead of a flat node image. Cannot be combined with node."
    )]
    view: bool,
}

type Decode = fn(Value) -> Result<Command, String>;

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct ExportArgs {
    #[schemars(
        description = "Material JSON files to export, e.g. library/Hiversaire_07.json; relative paths resolve from the editor's working directory"
    )]
    paths: Vec<PathBuf>,
    #[schemars(description = "Directory receiving patachon.c/.h and patachon_data.h; default tests/export")]
    output_dir: Option<PathBuf>,
    #[schemars(description = "Texture size: 256, 1024, 2048 or 4096; default 1024")]
    size: Option<u32>,
}

struct ToolEntry {
    tool: Tool,
    decode: Decode,
}

macro_rules! entry {
    ($name:literal, $description:literal, $args:ty, $decode:expr) => {{
        let schema = schemars::schema_for!($args).to_value();
        ToolEntry {
            tool: Tool::new(
                $name,
                $description,
                Arc::new(schema.as_object().unwrap().clone()),
            ),
            decode: |args| {
                let args =
                    serde_json::from_value::<$args>(args).map_err(|error| error.to_string())?;
                ($decode)(args)
            },
        }
    }};
}

fn tools() -> Vec<ToolEntry> {
    use Command::*;
    vec![
        entry!(
            "list_node_types",
            "Discover built-in node types, port names, parameter types, defaults, ranges and enum values before editing.",
            Empty,
            |_| Ok(ListNodeTypes)
        ),
        entry!(
            "get_graph",
            "Read the live root material, including IDs, positions, parameters, links (each node's inputs), Markdown notes (stored under the legacy `rugs` JSON key), group bodies, published definitions, and material output.",
            Empty,
            |_| Ok(GetGraph)
        ),
        entry!(
            "get_app_options",
            "Read all live desktop options (panel visibility, UI colors, the built-in preview mesh and grid settings, and whether the local MCP server is enabled).",
            Empty,
            |_| Ok(GetAppOptions)
        ),
        ToolEntry {
            tool: Tool::new(
                "set_app_options",
                "Apply and persist a partial patch of desktop options. Omitted fields stay unchanged. Returns the full updated options. This does not affect graph undo history. Setting mcp_enabled to false stops the server after this reply; re-enable it locally or through offline native settings.",
                Arc::new(patachon_core::options::Options::patch_schema()),
            ),
            decode: |patch| Ok(SetAppOptions(patch)),
        },
        entry!(
            "create_note",
            "Add a movable Markdown note behind the root graph's nodes in one undo step. Returns the note ID, separate from node IDs.",
            CreateNote,
            |a: CreateNote| Ok(Edit(LiveEdit::CreateRug(patachon_core::Rug {
                position: a.position,
                size: a.size.unwrap_or(patachon_core::Rug::DEFAULT_SIZE),
                markdown: a.markdown
            })))
        ),
        entry!(
            "create_node",
            "Add a built-in or published node to the root graph and return its ID. Defaults fill omitted parameters. Omitting position also lays out and frames the graph in the editor.",
            Create,
            |a: Create| Ok(Edit(LiveEdit::Create {
                kind: a.kind,
                position: a.position,
                params: a.params,
                revision: a.revision.map(|r| Revision {
                    id: r.id,
                    revision: r.revision
                })
            }))
        ),
        entry!(
            "delete_node",
            "Delete a root node and its links. Clears the material output if it pointed to that node.",
            NodeId,
            |a: NodeId| Ok(Edit(LiveEdit::Delete(a.id)))
        ),
        entry!(
            "set_params",
            "Set one or more parameters on a root node in one undo step.",
            SetParams,
            |a: SetParams| Ok(Edit(LiveEdit::SetParams(a.id, a.params)))
        ),
        entry!(
            "connect",
            "Connect a source output (usually out) to a destination input. Replaces an existing link at that input; cycles are rejected.",
            Link,
            |a: Link| Ok(Edit(LiveEdit::Connect {
                source: a.source.into(),
                destination: a.destination.into()
            }))
        ),
        entry!(
            "disconnect",
            "Remove the link feeding the specified destination input.",
            Socket,
            |a: Socket| Ok(Edit(LiveEdit::Disconnect(a.into())))
        ),
        entry!(
            "group",
            "Group root nodes by ID, preserving connections to unselected nodes, and return the new group ID.",
            Group,
            |a: Group| Ok(Edit(LiveEdit::Group(a.ids, a.name)))
        ),
        entry!(
            "ungroup",
            "Expand a root group into its constituent nodes, returning their new IDs.",
            NodeId,
            |a: NodeId| Ok(Edit(LiveEdit::Ungroup(a.id)))
        ),
        entry!(
            "publish",
            "Publish the root material or a group as a reusable node definition. Returns a revision usable with create_node (type published). The root must have an output.",
            Publish,
            |a: Publish| Ok(Edit(LiveEdit::Publish(a.group_path, a.name)))
        ),
        entry!(
            "set_output",
            "Set the material output to this node output socket. For ordinary nodes use port out.",
            Socket,
            |a: Socket| Ok(Edit(LiveEdit::SetOutput(a.into())))
        ),
        entry!(
            "auto_layout",
            "Arrange the root graph in dependency columns and frame it in the editor. Inputs appear to the left of their consumers.",
            Empty,
            |_| Ok(Edit(LiveEdit::AutoLayout))
        ),
        entry!(
            "new_graph",
            "Replace the current document with a blank material. The previous document can be restored with undo; it is not saved automatically.",
            Empty,
            |_| Ok(New)
        ),
        entry!(
            "save",
            "Save the live material to a local JSON file. Changes the current document path and marks it saved; the disk write is not undoable.",
            FilePath,
            |a: FilePath| Ok(Save(a.path))
        ),
        entry!(
            "load",
            "Load a local Patachon JSON material into the editor. Returns migration warnings; use undo to restore the previous document.",
            FilePath,
            |a: FilePath| Ok(Load(a.path))
        ),
        entry!(
            "undo",
            "Undo the last graph edit in the live editor, whether made manually or through MCP.",
            Empty,
            |_| Ok(Undo { redo: false })
        ),
        entry!(
            "redo",
            "Redo the last undone edit in the live editor.",
            Empty,
            |_| Ok(Undo { redo: true })
        ),
        entry!(
            "render_preview",
            "Read the latest node preview or flat material output as a PNG image. Does not change the graph.",
            RenderArgs,
            |a: RenderArgs| {
                let size = a.size.unwrap_or(256);
                if !(16..=4096).contains(&size) {
                    return Err("size must be between 16 and 4096 pixels".into());
                }
                if a.view && a.node.is_some() {
                    return Err("view cannot be combined with node".into());
                }
                Ok(Command::Render {
                    node: a.node,
                    size,
                    view: a.view,
                })
            }
        ),
        entry!(
            "export_code",
            "Export material JSON files as a small C program for a 64 KB demo: patachon.c replays the recorded passes with the caller's OpenGL 3.3 context and returns an array of textures; patachon.h enables only the node shaders the graphs use and defines texture indices such as HIVERSAIRE_07_TEXTURE0. Returns a size report. Does not change the live graph.",
            ExportArgs,
            |a: ExportArgs| {
                if a.paths.is_empty() {
                    return Err("paths must list at least one material".into());
                }
                Ok(Command::ExportCode {
                    paths: a.paths,
                    output_dir: a.output_dir.unwrap_or_else(|| PathBuf::from("tests/export")),
                    size: a.size.unwrap_or(1024),
                })
            }
        ),
    ]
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

#[derive(Clone)]
struct Server {
    events: EventLoopProxy<Event>,
    generation: u64,
    tools: Arc<Vec<ToolEntry>>,
    in_flight: Arc<Semaphore>,
    shutdown: CancellationToken,
}

impl ServerHandler for Server {
    fn get_info(&self) -> ServerConfig {
        ServerConfig::new(ServerCapabilities::builder().enable_tools().build())
            .with_instructions("Controls the live Patachon material editor. Inspect list_node_types and get_graph first. Graph mutations operate on the root material and are individually undoable. Render the output after connecting nodes. Use get_app_options and set_app_options to read or persist desktop preferences outside graph undo history.")
    }

    async fn on_initialized(&self, _: NotificationContext<RoleServer>) {
        let _ = self
            .events
            .send_event(Event::McpStatus(self.generation, Status::ClientConnected));
    }

    async fn list_tools(
        &self,
        _: Option<PaginatedRequestParams>,
        _: RequestContext<RoleServer>,
    ) -> Result<ListToolsResult, ErrorData> {
        Ok(ListToolsResult::with_all_items(
            self.tools.iter().map(|e| e.tool.clone()).collect(),
        ))
    }

    async fn call_tool(
        &self,
        request: CallToolRequestParams,
        _: RequestContext<RoleServer>,
    ) -> Result<CallToolResponse, ErrorData> {
        let result = match self.dispatch(request).await {
            Ok(Reply::Json(value)) => CallToolResult::structured(value),
            Ok(Reply::Image(png)) => CallToolResult::success(vec![ContentBlock::image(
                STANDARD.encode(png),
                "image/png",
            )]),
            Err(error) => CallToolResult::error(vec![ContentBlock::text(error)]),
        };
        Ok(result.into())
    }
}

fn canonical_tool_name(name: &str) -> &str {
    match name {
        "create_rug" => "create_note",
        _ => name,
    }
}

impl Server {
    async fn dispatch(&self, request: CallToolRequestParams) -> Result<Reply, String> {
        let _permit = self
            .in_flight
            .try_acquire()
            .map_err(|_| "Too many concurrent Patachon calls; retry later")?;
        let name = request.name.as_ref();
        let validate = || {
            let tool = self
                .tools
                .iter()
                .find(|e| e.tool.name == canonical_tool_name(name))
                .ok_or_else(|| format!("Unknown tool {name}"))?;
            (tool.decode)(Value::Object(request.arguments.unwrap_or_default()))
        };
        let command = match validate() {
            Ok(command) => command,
            Err(error) => {
                let _ = self
                    .events
                    .send_event(Event::McpLog(format!("[MCP] {name}: {error}")));
                return Err(error);
            }
        };
        let (reply, receive) = oneshot::channel();
        self.events
            .send_event(Event::McpRequest(Request {
                name: name.into(),
                command,
                reply,
                shutdown: self.shutdown.clone(),
            }))
            .map_err(|_| "Editor is closed")?;
        tokio::select! {
            _ = self.shutdown.cancelled() => Err("MCP server is stopped".into()),
            response = tokio::time::timeout(Duration::from_secs(30), receive) =>
                response.map_err(|_| "Editor did not respond within 30 seconds")?
                    .map_err(|_| "Editor closed before replying")?,
        }
    }
}

pub struct Listener {
    shutdown: CancellationToken,
    drain: CancellationToken,
}

impl Listener {
    pub fn start(
        port: NonZeroU16,
        events: EventLoopProxy<Event>,
        generation: u64,
    ) -> std::io::Result<Self> {
        let shutdown = CancellationToken::new();
        let drain = CancellationToken::new();
        let serve_drain = drain.clone();
        let server = Server {
            events: events.clone(),
            generation,
            tools: Arc::new(tools()),
            in_flight: Arc::new(Semaphore::new(32)),
            shutdown: shutdown.clone(),
        };
        std::thread::Builder::new()
            .name("patachon-mcp".into())
            .spawn(move || {
                let result = tokio::runtime::Builder::new_current_thread()
                    .enable_all()
                    .build()
                    .and_then(|rt| rt.block_on(serve(server, port, serve_drain)));
                let status = match result {
                    Ok(()) => Status::Stopped,
                    Err(error) => Status::Failed(error.to_string()),
                };
                let _ = events.send_event(Event::McpStatus(generation, status));
            })?;
        Ok(Self { shutdown, drain })
    }

    pub fn stop_after_response(&self) {
        self.drain.cancel();
    }
}

impl Drop for Listener {
    fn drop(&mut self) {
        self.shutdown.cancel();
    }
}

async fn serve(server: Server, port: NonZeroU16, drain: CancellationToken) -> std::io::Result<()> {
    let listener =
        tokio::net::TcpListener::bind((std::net::Ipv4Addr::LOCALHOST, port.get())).await?;
    let token = server.shutdown.clone();
    let config = StreamableHttpServerConfig::default()
        .with_allowed_hosts([format!("127.0.0.1:{port}"), format!("localhost:{port}")])
        .enforce_origin_validation()
        .with_max_request_body_bytes(1024 * 1024)
        .with_cancellation_token(token.clone());
    let _ = server
        .events
        .send_event(Event::McpStatus(server.generation, Status::Listening));
    let service = StreamableHttpService::new(
        move || Ok(server.clone()),
        Arc::new(LocalSessionManager::default()),
        config,
    );
    let router = axum::Router::new().route_service("/mcp", service);
    // Stop accepting connections without cancelling the in-flight disabling call.
    let accept =
        axum::serve(listener, router).with_graceful_shutdown(drain.clone().cancelled_owned());
    tokio::select! {
        result = accept => result,
        _ = token.cancelled() => Ok(()),
        _ = async {
            drain.cancelled().await;
            // Bound shutdown when a client keeps an SSE stream open.
            tokio::time::sleep(Duration::from_secs(5)).await;
        } => Ok(()),
    }
}

pub fn url(port: NonZeroU16) -> String {
    format!("http://127.0.0.1:{port}/mcp")
}

pub fn port() -> Result<NonZeroU16, String> {
    let mut args = std::env::args_os().skip(1);
    let mut port = None;
    while let Some(arg) = args.next() {
        if arg != "--mcp-port" || port.is_some() {
            return Err(format!(
                "Unexpected argument {arg:?}; usage: patachon [--mcp-port PORT]"
            ));
        }
        port = Some(args.next().ok_or("Missing value for --mcp-port")?);
    }
    let value = port
        .or_else(|| std::env::var_os("PATACHON_MCP_PORT"))
        .unwrap_or_else(|| "7878".into());
    value
        .to_str()
        .and_then(|value| value.parse().ok())
        .ok_or_else(|| format!("Invalid MCP port {value:?}; expected 1–65535"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tool_mapping_uses_schema_names_and_rejects_bad_arguments() {
        let tools = tools();
        let decode = |name| tools.iter().find(|e| e.tool.name == name).unwrap().decode;
        assert!(matches!(
            decode("create_node")(json!({"type":"solid","position":[1,2]})).unwrap(),
            Command::Edit(LiveEdit::Create {
                position: Some([1.0, 2.0]),
                ..
            })
        ));
        assert!(decode("create_node")(json!({"kind":"solid"})).is_err());
        assert!(decode("connect")(json!({"source":{"node": 1,"port":"out"}})).is_err());
        assert!(decode("render_preview")(json!({"size": 4097})).is_err());
        assert!(decode("render_preview")(json!({"node": 1, "view": true})).is_err());
        assert!(decode("render_preview")(json!({"size": 4096})).is_ok());
    }
}
