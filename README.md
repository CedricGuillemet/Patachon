# Patachon

![Patachon showing the lava material graph and its 3D sphere preview](docs/images/editor-lava.png)

[Open the lava graph](library/lava2.json) · [View the 2D render](docs/images/lava-output.png)

![Material graph, node palette, and 3D preview](docs/images/editor-material.png)
![Shape and Transform nodes in the editor](docs/images/editor-shape.png)

A Rust/OpenGL procedural material editor for Windows, Linux, and macOS, plus a WebGL2 build you can [try in the browser](https://cedricguillemet.github.io/patachon/app/). Online docs: [cedricguillemet.github.io/patachon](https://cedricguillemet.github.io/patachon/).

## Features

- **156 built-in nodes:** generators, masks, filters, compositing, normals, and material channels.
- Dockable graph editor with node previews, searchable thumbnail palette, minimap, and undo/redo.
- Editable groups, published reusable nodes, pinned parameters, and Markdown notes.
- Full-panel 2D/3D previews with height displacement, editable directional lighting, and soft grid shadows.
- Progressive texture generation: 1024 while editing, then 2048 and 4096 after successive idle seconds.
- Consumer-counted intermediate texture reuse, small node previews, and live texture/estimated VRAM counters.
- Versioned JSON materials, image inputs, live GLSL, and Python/Lua script tabs.
- C/Python/Lua APIs and a localhost MCP server for building graphs from chat.
- **Export code:** bake library graphs into a tiny standalone C/OpenGL runtime for 64 KB demos; it strips unused node shaders and needs no JSON or editor ([docs/binary-runtime.md](docs/binary-runtime.md)).

Every built-in has a [reference page, editable example, and render captures](docs/nodes/index.md).

For offline HTML browsing, run `python -m pip install -r scripts/requirements-docs.txt`,
then `python scripts/build_docs_html.py`. Open `docs/html/index.html` or
`docs/html/nodes/index.html` directly in a browser. Node indexes show a thumbnail
beside every name. Generated HTML and its image copies stay in `docs/html`
(ignored by Git); rebuild after editing Markdown.

## Build

Install **Rust 1.95+** and a driver supporting **OpenGL 3.3 core**. Windows also needs Visual Studio C++ Build Tools and the Windows SDK; macOS needs Xcode command-line tools.

On Ubuntu, install `pkg-config`, `libx11-dev`, `libxkbcommon-dev`, `libwayland-dev`, and `libgl1-mesa-dev`, and run the editor from a graphical desktop.

From the repository root:

```text
cargo build --release --locked
cargo run --release --locked
```

The Windows executable is `target\release\patachon.exe`. macOS requests OpenGL 4.1 core; **macOS rendering is not verified**.

The browser build (WebGL2, no MCP, scripts, code export or image-file nodes) is described in [docs/web.md](docs/web.md).

## Builds and releases

CI builds and tests Windows x64, Linux x64, and both Apple Silicon and Intel macOS. Successful builds on `main` publish numbered releases: `0.1.0`, `0.2.0`, and so on. Each new revision increments the middle component; reruns reuse that revision's tag. Archives include the release number. macOS binaries are unsigned and not notarized, and Linux binaries target Ubuntu 22.04 or compatible systems. Publishing requires GitHub Actions to have write access to repository contents. CI also builds the wasm app; on `main` it adds `patachon-web.zip` to the release and deploys the docs plus the app to [cedricguillemet.github.io/patachon](https://cedricguillemet.github.io/patachon/) (see [docs/web.md](docs/web.md)).

## Use

Open an example from `docs/examples`, or choose **File > New**. Press **Tab** or right-click to find a node; drag from the palette to add it. Connect output pins to input pins, edit Properties, and choose **Set material output** for the 3D preview.

Press **F** to frame the graph. Middle-drag to pan, scroll to zoom, and use **Ctrl+Z / Ctrl+Y** for undo/redo (macOS: **Cmd+Z / Cmd+Shift+Z**). Save editable JSON with **File > Save**. **Window > Options** controls styling, panels, and preview settings.

For Copilot Chat, start the editor and add an **HTTP / Streamable HTTP** MCP server in **Customize > Installed > MCP servers** with URL **`http://127.0.0.1:7878/mcp`**. Tools modify the live document; use only on a trusted machine.

See the [editor and bindings guide](docs/guide.md), [options API](docs/app-options.md), and [node reference](docs/nodes/index.md).

Try the [original brown cliff granite example](docs/granite-example.md) for connected color, height, normal, roughness, and AO maps.

Binary export and its embedded C/OpenGL runtime are [planned, not implemented](docs/binary-runtime.md). The OpenPBR preview is approximate, not a complete surface closure. Bundled assets and their licenses are listed in the [guide](docs/guide.md).
