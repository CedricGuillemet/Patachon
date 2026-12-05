# Patachon

A dockable procedural material editor. Build and run with Rust 1.95 or newer:

```text
cargo run --release --locked
cargo test --workspace --locked
```

On Windows, install the Visual Studio C++ build tools and Windows SDK for the MSVC Rust toolchain, and use a graphics driver with OpenGL 3.3 core support. On macOS, install the Xcode command line tools; the app requests Apple's OpenGL 4.1 core profile. macOS rendering has not been verified.

The editor opens with an editable example. **File → New** starts a blank material. Right-click the canvas or press **Tab** to search for a node, or drag one from the tile palette. **Images**, **Text**, and **Both** change the tiles. Dropping an input-capable node onto a link inserts it between the existing endpoints. Drag an output pin to an input pin to connect them. Drag a connected input to a different input to move its link, or drop it in empty space to disconnect. Click a link and press **Delete** to remove it. Use the wheel to zoom, middle-drag or drag in the minimap to pan, and Ctrl-click (or Shift-click) or drag a box to multi-select nodes.

Properties shows the selected node's output in a framed checkerboard. Drag the handles to edit a Shape or to translate, rotate, and scale a Transform. Shape produces an opaque black-and-white SDF mask; Transform samples through inverse TRS and outputs transparency outside the source. GLSL's **Open Script** button opens a separate syntax-colored editor with live compilation. Choose **Set material output** to change what appears in the 3D Preview, which supports Plane, Sphere, Box, and 2D. In 3D modes the curved floor grid shares the mesh's camera and depth buffer. The editor redraws on demand rather than continuously while idle.

Use **Edit → Group Selection** to make a composite. Rename it in Properties; double-click it to edit its inner graph and use **Back** to return. A group's properties show its members' pinned parameters, or all editable member parameters if none are pinned. **Edit → Publish** snapshots the current graph as a revisioned palette node. Existing instances keep their saved revision when the same name is published again. Use **File → Import Published Nodes** to import palette entries from another material. Use **Ctrl+Z / Ctrl+Y** (or **Cmd+Z / Cmd+Shift+Z**) for undo and redo.

**File → Save** stores editable versioned JSON. The Logger reports migrations, invalid fields, and unavailable node types. Old Rectangle and Sphere nodes still render as saved but cannot be added to new graphs. Unknown node data is retained on save; unrecognized node types render as magenta stripes. Missing or unreadable image files and GLSL with no last valid program stop evaluation and display a pixel-art bomb on the broken nodes. During editing, GLSL compile errors are logged in red and the last valid program keeps running with current inputs. File accepts PNG, JPEG, BMP, TGA, GIF, TIFF, and WebP; relative paths resolve from the material file's directory. The [built-in node reference](docs/nodes/README.md) includes screenshots and parameter descriptions.

OpenPBR Surface uses the [OpenPBR Surface](https://academysoftwarefoundation.github.io/OpenPBR/) parameter schema, but outputs an RGBA swatch, not a physically complete surface closure. The swatch approximates the substrate, specular and coat lobes, fuzz, transmission tint, subsurface color, thin-film tint, and emission. Transmission depth, scattering and dispersion, subsurface radius and scattering anisotropy, and thin-walled behavior are preserved in JSON but do not change the preview.

## C, Python, and Lua API

The [C header](bindings/include/patachon.h) defines a thread-affine API for JSON, node metadata, graph editing, bounds, and PNG rendering. Rendering uses the same OpenGL evaluator as the editor; it requires a working graphics driver and window-system access even with its hidden window. Use it from the main thread on macOS. PNGs contain top-down, straight RGBA8 pixels with linear RGB.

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
