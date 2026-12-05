# Patachon

A dockable procedural material editor. Build and run with Rust 1.95 or newer:

```text
cargo run --release --locked
cargo test --workspace --locked
```

On Windows, install the Visual Studio C++ build tools and Windows SDK for the MSVC Rust toolchain, and use a graphics driver with OpenGL 3.3 core support. On macOS, install the Xcode command line tools; the app requests Apple's OpenGL 4.1 core profile. macOS rendering has not been verified.

On Ubuntu, install `pkg-config`, `libx11-dev`, `libxkbcommon-dev`, `libwayland-dev`, and `libgl1-mesa-dev` before building. Running requires a graphical desktop and an OpenGL 3.3-capable driver.

## Builds and releases

Pull requests build and test on Windows x64, Linux x64, and both Apple Silicon and Intel macOS. A successful push to `main` (including a merged pull request) publishes a GitHub release tagged `build-<commit SHA>` with GitHub-generated release notes and archives for all four targets. Rerunning the workflow updates the assets on that commit's release. The macOS binaries are unsigned and not notarized; the Linux binary targets Ubuntu 22.04 or compatible systems. Releases require GitHub Actions to have permission to write repository contents.

The editor opens with an editable example. **File → New** starts a blank material. Right-click the canvas or press **Tab** to search for a node, or drag one from the tile palette. **Images**, **Text**, and **Both** change the tiles. Dropping an input-capable node onto a link inserts it between the existing endpoints. Drag an output pin to an input pin to connect them. Drag a connected input to a different input to move its link, or drop it in empty space to disconnect. Click a link and press **Delete** to remove it. Use the wheel to zoom, middle-drag or drag in the minimap to pan, and Ctrl-click (or Shift-click) or drag a box to multi-select nodes.

Use **Edit → Reorder Graph** to put each input immediately to the left of its nearest consumer in one undoable step. If an input feeds consumers in different columns, some links must span more than one column. Press **F** over the graph or choose **View → Frame Graph** to fit it in view. **Window** toggles the editor panels and opens **Options** to edit ImGui colors. Colors and window visibility save automatically to `options.json` in `%APPDATA%\Patachon` on Windows or `~/Library/Application Support/Patachon` on macOS. Set `PATACHON_CONFIG_DIR` to override the directory.

Add a **Note** from the **Notes** category to document part of a graph. Drag its exposed background to move it or its lower-right corner to resize it. Double-click to edit its Markdown in a Script tab, or select it and press **Delete** to remove it. Notes sit behind nodes, save with the material, and do not affect rendering. Headings, paragraphs, lists, and code blocks render directly on the canvas; links and images are not interactive. Use `create_note` in MCP. Existing graphs keep the `rugs` JSON key, and older automations can still call `create_rug`.

Properties shows the current name in the **Node name** field (Enter applies; clearing restores the default for built-ins) and lets you resize the framed preview by dragging its lower bar. Drag the handles to edit a Shape or to translate, rotate, and scale a Transform. Shape produces an opaque black-and-white SDF mask; Transform samples through inverse TRS and outputs transparency outside the source. Sine generates a directional grayscale wave, Normalize converts height to an OpenGL tangent-space normal map (+Y up), and Ambient Occlusion darkens recessed areas using the height map. Perturb uses separate U and V displacement maps.

GLSL's **Open Script** opens a syntax-colored live shader in a tab. Use **New script** in the Script window to create a Python or Lua scratch tab. The **Run** icon beside it runs the selected scratch tab or recompiles the selected GLSL shader. Scratch tabs are session-only. The runner executes trusted code with your user permissions in the material directory, using `python` (Windows), `python3` (macOS), or `lua` on `PATH`; override the executable with `PATACHON_PYTHON` or `PATACHON_LUA`. The Logger shows standard output and errors.

Choose **Set material output** to change what appears in the 3D Preview. Drag to orbit and scroll to zoom. Use the icon toolbar for Plane, Sphere, Box, 2D, Suzanne, and the two-level grid. In the **Window → Options…** modal, select **Colors** for ImGui styling or **3D Preview** to change the grid line color, fill color, and line thickness live. These settings are saved in `options.json`. **Load glTF** imports static triangle geometry from `.gltf` or `.glb`, including scene transforms and UVs; the preview uses the current Patachon material rather than imported materials. Imported meshes are normalized onto the same floor as the grid, with the orbit centered on their bounds; animation, skinning, and compressed geometry are not previewed. The editor redraws on demand rather than continuously while idle.

Use **Edit → Group Selection** to make a composite. Rename it in Properties; double-click it to edit its inner graph and use **Back** to return. A group's properties show its members' pinned parameters, or all editable member parameters if none are pinned. **Edit → Publish** snapshots the current graph as a revisioned palette node. Existing instances keep their saved revision when the same name is published again. Use **File → Import Published Nodes** to import palette entries from another material. Use **Ctrl+Z / Ctrl+Y** (or **Cmd+Z / Cmd+Shift+Z**) for undo and redo.

**File → Save** stores editable versioned JSON. The Logger reports migrations, invalid fields, and unavailable node types. Old Rectangle and Sphere nodes still render as saved but cannot be added to new graphs. Unknown node data is retained on save; unrecognized node types render as magenta stripes. Missing or unreadable image files and GLSL with no last valid program stop evaluation and display a pixel-art bomb on the broken nodes. During editing, GLSL compile errors are logged in red and the last valid program keeps running with current inputs. File accepts PNG, JPEG, BMP, TGA, GIF, TIFF, and WebP; relative paths resolve from the material file's directory. The [built-in node reference](docs/nodes/index.md) includes screenshots and parameter descriptions.

For File sizing, **Stretch** fills the output, **Expand** preserves aspect ratio and crops with adjustable Crop X/Y, and **Fit** preserves aspect ratio with black bars. **sRGB** (the previous behavior) decodes color into linear working values, so middle gray is numerically darker in a linear preview. **Linear** leaves the samples unchanged and is appropriate for data textures. These are interpretations of the source, not an ICC profile conversion.

OpenPBR Surface uses the [OpenPBR Surface](https://academysoftwarefoundation.github.io/OpenPBR/) parameter schema, but outputs an RGBA swatch, not a physically complete surface closure. Node previews and graph screenshots shade a UV-mapped sphere; graph output and downstream inputs continue to use the original flat swatch. The main highlight's roughness is called **Specular roughness**; a map connected to the corresponding input overrides the slider. Diffuse, coat, and fuzz have separate roughness controls. Transmission depth, scattering and dispersion, subsurface radius and scattering anisotropy, and thin-walled behavior are preserved in JSON but do not change the preview.

## Build materials from Copilot Chat

Start Patachon on the same computer as the GitHub Copilot desktop app. The MCP server is enabled by default; turning it off persists across launches. The dot at the far right of the menu bar is green when the server is running and dim otherwise. Hover for the URL and status, or click to stop or restart the server. In Copilot, open **Customize → Installed → MCP servers**, add a server named `patachon`, select **HTTP** (Streamable HTTP), and enter **`http://127.0.0.1:7878/mcp`**. Save it and enable the Patachon tools in chat. For a different port, launch with `patachon --mcp-port 7879` or set `PATACHON_MCP_PORT=7879`, and update the URL.

Example prompt: “In Patachon, start a blank material, connect a Worley noise node through a threshold and a blend, set the material output, and show me a 256×256 preview.”

Tools work on the open editor document, not a separate copy. Graph edits, including New and Load, use the same undo history as manual edits; saving writes to disk and is not undoable. Relative Save/Load paths resolve from the open material directory (or the app's working directory for an untitled document). The Logger shows the endpoint, initialized clients, and tool calls. The server only listens on loopback and rejects browser-originated requests, but it has no authentication for local processes. Enable it only on a trusted machine and do not expose it through a proxy or tunnel.

Browse the [built-in node reference](docs/nodes/index.md) for node parameters, editable example graphs, and render captures.

To verify the endpoint without Copilot, start a separate editor instance on a test port, then run `python scripts/test_mcp.py --url http://127.0.0.1:7879/mcp`. The script replaces the live document in that instance; use `--preview` to write its returned PNG.

See the [application options API](docs/app-options.md) for live MCP options and offline C, Python, and Lua configuration.

## C, Python, and Lua API

The [C header](bindings/include/patachon.h) defines a thread-affine API for JSON, node metadata, graph editing, bounds, and PNG rendering. Rendering uses the same OpenGL evaluator as the editor; it requires a working graphics driver and window-system access even with its hidden window. Use it from the main thread on macOS. PNGs contain top-down, straight RGBA8 pixels with linear RGB. `pata_graph_screenshot_png_ex` can hide input labels; in Python use `screenshot_png(show_input_names=False)`, and in Lua use `screenshot_png(false)` or pass the flag after the four clip coordinates.

Build the Python and Lua bindings from the repository root with CMake 3.24+, a C++17 compiler, and Python 3.9+:

```powershell
python -m venv .\target\bindings-venv
.\target\bindings-venv\Scripts\Activate.ps1
python -m pip install -r .\bindings\requirements.txt
cmake -S .\bindings -B .\target\bindings "-DPython_EXECUTABLE=$env:VIRTUAL_ENV\Scripts\python.exe"
cmake --build .\target\bindings --config Release
$env:PYTHONPATH = (Resolve-Path .\target\bindings\Release).Path
python .\scripts\generate_node_docs.py
python .\scripts\test_render.py
$env:LUA_CPATH = "$env:PYTHONPATH\?.dll"
.\target\bindings\Release\patachon_lua_host.exe .\scripts\test_lua.lua
```

With a single-configuration CMake generator, use the build directory itself instead of its `Release` subdirectory. CMake builds the Rust library plus the Lua 5.4 runtime and interpreter used by the smoke test. Set `PATACHON_PYTHON=OFF` or `PATACHON_LUA=OFF` to skip a binding. Regenerate the docs and palette assets after changing built-in nodes, then rebuild the editor to embed the thumbnails. Use `scripts/test_render.py --update` only to intentionally replace the image regression references.

Binary export and the C/OpenGL runtime are deferred. See [the proposed format and runtime contract](docs/binary-runtime.md).

The native Rust canvas follows the interaction model of [ImGuizmo GraphEditor](https://github.com/CedricGuillemet/ImGuizmo/blob/master/src/GraphEditor.cpp).

Bundled preview and UI assets: [Suzanne](https://github.com/KhronosGroup/glTF-Sample-Assets/tree/main/Models/Suzanne) by Norbert Nopper / UX3D (CC0 1.0; repacked without materials), [cgltf 1.15](https://github.com/jkuhlmann/cgltf) (MIT; license in `cgltf.h`), and [Google Sans](https://fonts.google.com/specimen/Google+Sans) ([SIL Open Font License](crates/app/assets/GoogleSans-OFL.txt)).
Toolbar glyphs use [Font Awesome Free Solid 6.7.2](https://fontawesome.com/) ([license](crates/app/assets/FontAwesome-LICENSE.txt)).
