# Patachon — plan (v2, research settled)

Decisions recorded: procedural RGBA texture on preview mesh; sphere node = 2D sphere with height/shading; binary + C runtime designed now, implemented after editor milestone.

## Research findings (Rust ImGui / ImGuizmo)
- **dear-imgui-rs 0.23** (Latias94): Dear ImGui 1.93.1 WIP **docking branch** via cimgui, `dear-imgui-glow` (OpenGL, glow 0.18) + `dear-imgui-winit` (winit 0.30) backends. The editor uses a single OS window.
- **dear-imguizmo** in that ecosystem binds only the 3D gizmo (cimguizmo C API) plus a *minimal pure-Rust* GraphEditor approximation.
- ImGuizmo repo has no Rust bindings for GraphEditor (1.3k loc), ImSequencer (0.8k), ImCurveEdit (0.5k), ImGradient, ImZoomSlider, ImVectorEditor, ImLightRig.
- **Full crate conversion is feasible** (~7.5k loc C++): `cc` build against dear-imgui-sys headers, C shims with function-pointer trampolines for the virtual `Delegate` interfaces (GraphEditor, Sequencer, CurveEdit), safe Rust traits on top. Risks: uses `imgui_internal.h` → ImGui version must match dear-imgui-sys exactly (ImGuizmo is 1.92.5 WIP, dear-imgui-sys 1.93.1 WIP). Kept out of Patachon scope; separate follow-up if wanted.
- **For Patachon**: native Rust port of GraphEditor.cpp (`patachon-graph` crate) built on dear-imgui-rs draw lists. Required extensions beyond the C++: in-node preview textures, variable input count, group/composite nodes, transactional callbacks for undo.

## Stack
Rust workspace, winit + glutin + glow, OpenGL **3.3 core** (macOS 4.1 core max, Windows any), serde/serde_json, glam, log + in-app logger sink, rfd file dialogs.

## Crates
- `patachon-core` — graph model, node registry, JSON + migrations, evaluation order, dirty propagation, groups, published defs, undo/redo commands. No GL/UI.
- `patachon-render` — GL texture pipeline: per-node fragment shaders, FBO ping-pong, texture cache, meshes (plane, sphere, 2D quad).
- `patachon-graph` — Rust GraphEditor port.
- `patachon-app` — docked UI: graph (center), properties, logger, palette, 3D view (toolbar combobox: Plane / Sphere / 2D).

## Data model / JSON compatibility
- File: `{ "format": "patachon.material", "version": N, graph, definitions[], output }`.
- Node: stable id, `type` string, `type_version`, params as name→value map, inputs by port name, editor position.
- Load pipeline: document migrations (by version) → per-node param migrations (by type_version) → validation. Unknown node types kept as opaque placeholder nodes (data preserved, rendered as error); unknown params preserved; missing params defaulted; every issue logged with node id/type. Original file never overwritten on load.

## Nodes (first pass)
Rectangle (size, position, corner radius, softness) · Sphere (radius, center, light dir, height/shading) · Solid color · Threshold (level, smoothness) · Layers (blend mode, per-input opacity, always N+1 inputs) · Multiply (= 2-input blend with Multiply mode, shared code) · Noise (value, Perlin, simplex, Voronoi/Worley F1/F2/edge, white; seed, scale, octaves fBm) · Blur (box, Gaussian separable, directional) · Interpolate (linear RGB, sRGB-gamma, Oklab, HSV; factor or mask input).
All textures RGBA16F, linear, premultiplied-off alpha documented; clamp sampling.

## Editor features
Pan/zoom, link drag, multi-select, quad select, delete; Tab or right-click → searchable node popup; node previews; parameter edits cascade downstream (dirty flags); undo/redo (Ctrl+Z / Ctrl+Y), slider drags coalesced to one entry; group selection → composite node with boundary ports, ungroup, open-to-edit with breadcrumb; publish graph → palette node, instances reference definition id + revision, definitions embedded in the saved file; recursion rejected.

## Milestone (this pass)
Create graph → save JSON → reload → rendered on mesh in 3D view. Unit tests: JSON round-trip, migrations, unknown nodes, dirty propagation, layer port growth, undo/redo, group/ungroup, publish persistence. Build verified on Windows; macOS needs a run on your Mac (I cannot verify rendering there).

## Deferred (designed only)
Binary export: versioned header, string-free opcode stream (u8 op, varint params, quantized floats), topological order, no editor data. C runtime: single .c/.h, GL ES 2 / GL 3.3 shader set shared with editor GLSL, `patachon_generate(blob, size, out_tex)`.

## Editor and tooling follow-up

1. Extend the node registry with help, Blend, an OpenPBR Surface parameter node, File, and GLSL. Share GPU evaluation across the desktop and native API. Keep the last compiling shader for live editing, but validate a newly opened graph before running it and flag broken nodes.
2. Share graph geometry between the canvas and screenshot API. Add palette thumbnails and drop-to-insert, a navigable minimap, in-app discard confirmation, group parameter promotion, and interactive selected-node previews. Extend the mesh preview with a box, two-axis orbit, and an optional curved grid.
3. Expose a C ABI with caller-owned graph handles and explicit result lifetimes. Layer pybind11 and SWIG/Lua over it. Generate Markdown and palette previews with Python, and use the same API to compare the rendered outputs of node and combination graphs against portable references.

## Pass 3: interaction and render polish

1. Make desktop frames event-driven, including a bounded follow-up for queued input and edits. Tile the palette in all three display modes.
2. Select/delete links and rewire a connected input as one undoable edit. Preserve legacy Rectangle and Sphere output when loading old documents without offering those nodes for new graphs.
3. Add an opaque SDF Shape mask and inverse-UV TRS Transform with preview handles. Move GLSL editing to a separate syntax-colored window, frame the selected-node preview, and draw the curved grid with the mesh camera and depth buffer.
4. Regenerate docs, thumbnails and affected image references; verify the Windows editor, graph API and bindings.

## Pass 4: authoring and preview tools

1. Add persistent node names, topological layout, animated framing, and workspace visibility controls.
2. Use a tabbed Script window for graph shaders and runnable Lua/Python scratch scripts. Send script output to the Logger.
3. Improve the preview camera, grid, mesh import, and viewport controls; polish the interface and thumbnail assets.
4. Extend File sampling and color interpretation, add Sine, Normalize, and Perturb, and verify compatibility and generated references.

## Pass 5: editor preferences and material previews

1. Persist window visibility and editable ImGui colors independently of material JSON. Replace the toolbar bitmap with Font Awesome glyphs and consolidate Script actions.
2. Put dependencies directly to the left of their nearest consumer, use a single prefilled node name field, and adjust the 3D grid and horizontal orbit.
3. Keep normal maps in OpenGL tangent space, add heightmap ambient occlusion, and render OpenPBR previews on a UV-mapped sphere without changing graph output.
4. Regenerate the node reference and verify preferences, layout, GPU results, and the desktop controls.
