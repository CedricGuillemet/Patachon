# Application options API

Use the MCP tools `get_app_options` and `set_app_options` to read and change
the running Patachon editor. Pass only the fields you want to change, for example:

```json
{
  "windows": {"palette": false, "script": true},
  "colors": {"active_title": [0.25, 0.5, 0.75, 1]},
  "preview_3d": {"mesh": "sphere", "show_grid": true, "grid_line_thickness": 2}
}
```

The tools return the full option object. The setter applies and saves the
whole patch, or reports an error without applying any of it. Options are not
part of the material's undo history.

| Object | Fields |
| --- | --- |
| `windows` | `graph`, `palette`, `properties`, `preview`, `logger`, `script` (booleans) |
| `colors` | `window`, `popup`, `title`, `active_title`, `text`, `button` (RGBA arrays, each component 0–1) |
| `preview_3d` | `mesh` (`plane`, `sphere`, `box`, `flat`, or `suzanne`); `show_grid` (boolean); `grid_color`, `grid_fill_color` (RGB arrays, each component 0–1); `grid_line_thickness` (width multiplier 0.5–5); `height_scale` (normal displacement strength 0–1); `light` (object below) |
| `preview_3d.light` | `enabled`, `shadows` (booleans); `direction` (nonzero world-space XYZ towards the light, each component -1–1); `color` (RGB 0–1); `intensity` (0–4); `softness` (shadow filter radius 0–8 texels) |
| `mcp_enabled` | Boolean, defaults to `true`; enables the loopback MCP server |

Setting `mcp_enabled` to `false` allows the current call to reply before the
server shuts down. It remains off after restart. Re-enable it using the
editor's MCP indicator or, with the editor closed, set it to `true` through
the native API and relaunch. The port is selected through `--mcp-port` or
`PATACHON_MCP_PORT`, not `options.json`.

Imported meshes, orbit, zoom, and the Options dialog itself are session-only.
Importing a mesh does not change the saved built-in choice. Setting `mesh`
explicitly switches the live preview back to that built-in mesh. `flat` is
the 2D view; it does not render a grid even when `show_grid` is `true`.

`height_scale` displaces vertices by `(height - 0.5) * height_scale` along
their normals. It uses the height channel of a selected multi-channel
material output; ordinary single-channel graphs do not implicitly become
height maps. Flat 2D mode is unchanged. Built-in meshes have dense geometry;
imported glTF meshes keep their original vertex density. Use the lightbulb
button in 3D Preview or Window > Options > 3D Preview to edit these controls.
Disabling the directional light leaves ambient illumination and emission,
and disables its grid shadow.

The desktop evaluates material changes at 1024 square, then recomputes at
2048 after one idle second and 4096 after another. Camera and lighting edits
do not restart refinement. The preview window and MCP `get_graph.rendering`
show the actual target size. `render_preview` accepts up to 4096 pixels;
`view: true` captures the 3D view (768 native pixels), not a material texture.
Requests larger than the current image are resized; wait for the desired
generation size to read true high-resolution material pixels. Native node
API rendering remains at 256 pixels for compatibility.

The native bindings use the same JSON object and validation rules but
operate on **persisted options only**:

- C: `pata_app_get_options_json()` and `pata_app_set_options_json(json_patch)`.
  Free the getter's returned string with `pata_string_free`. The setter
  returns `1` on success, or `0` with details in `pata_last_error()`.
- Python: `patachon.get_app_options()` returns a dictionary and
  `patachon.set_app_options(patch)` takes a dictionary.
- Lua: `get_app_options_json()` returns a JSON string and
  `set_app_options_json(patch_json)` takes a JSON string and returns `true`.
  Both return `nil, message` on failure and live under the `patachon`
  namespace in `require("patachon_lua")`.

Close the editor before making native writes and avoid concurrent writers in
separate processes. The editor loads these settings at startup, does not
watch the file, and may overwrite external changes if still running. Set
`PATACHON_CONFIG_DIR` before launch or before calling the native bindings to
select a different configuration directory. Reading a missing file returns
defaults and does not create it.
