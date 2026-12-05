# Patachon — plan (v2, research settled)

Decisions recorded: procedural RGBA texture on preview mesh; sphere node = 2D sphere with height/shading; binary + C runtime designed now, implemented after editor milestone.

## Research findings (Rust ImGui / ImGuizmo)
- **dear-imgui-rs 0.22** (Latias94): Dear ImGui 1.93.1 WIP **docking branch** via cimgui, multi-viewport, `dear-imgui-glow` (OpenGL, glow 0.18) + `dear-imgui-winit` (winit 0.30) backends. Active (1.3k+ commits). → chosen UI stack.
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
