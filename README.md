# Patachon

A dockable procedural material editor. Build and run with Rust 1.95 or newer:

```text
cargo run --release --locked
cargo test --workspace --locked
```

On Windows, install the Visual Studio C++ build tools and Windows SDK for the MSVC Rust toolchain, and use a graphics driver with OpenGL 3.3 core support. On macOS, install the Xcode command line tools; the app requests Apple's OpenGL 4.1 core profile. macOS rendering has not been verified.

The editor opens with an editable example. **File → New** starts a blank material. Right-click the canvas or press **Tab** to search and add a node. Drag an output pin to an input pin to connect them; right-click a connected input to disconnect it. Use the wheel to zoom, middle-drag to pan, Ctrl-click (or Shift-click) or drag a box to select multiple nodes, and press Delete to remove them. In Properties choose **Set material output** to change what appears in the preview; the 3D Preview toolbar switches between Plane, Sphere, and 2D.

Use **Group Selection** to make a composite, double-click it to edit its inner graph, and use the breadcrumb to return. Group boundaries follow existing connections. **Publish** snapshots the current graph as a revisioned palette node: publish a group to carry its inputs and outputs, or publish the root to carry its material output. Existing instances keep their saved revision when the same name is published again. Use **File → Import Published Nodes** to bring palette entries from a saved material into a different material. Use **Ctrl+Z / Ctrl+Y** (or **Cmd+Z / Cmd+Shift+Z**) for undo and redo.

**File → Save** stores editable versioned JSON. Loading never writes back to disk. The Logger reports migrations, defaulted or invalid fields, and unavailable node types; unknown node data and parameters are retained on save. Unavailable nodes render as magenta stripes where their output is used. Node passes evaluate to clamped-sampling 256×256 linear RGBA16F textures with straight (not premultiplied) alpha.

Binary export and the C/OpenGL runtime are deferred. See [the proposed format and runtime contract](docs/binary-runtime.md).

The native Rust canvas follows the interaction model of [ImGuizmo GraphEditor](https://github.com/CedricGuillemet/ImGuizmo/blob/master/src/GraphEditor.cpp).
