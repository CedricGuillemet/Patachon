# Code export: embedded C texture runtime

**Edit > Export code** turns one or more material JSON files (usually from `library/`) into a small, self-contained C program for size-limited targets such as 64 KB demos. The generated code produces the final textures on the GPU at startup. Neither the editor nor the JSON is embedded: the graphs are pre-evaluated into a compact list of shader passes and baked constants.

## Generated files

Exports are written to the chosen folder. The Edit menu asks for the material files and then the output folder (both pickers open in the current document's folder). The MCP tool writes to `tests/export` when `output_dir` is omitted. The repository's sample export is in `tests/export`.

| File | Contents |
|---|---|
| `patachon.h` | Configuration and public API: `PTC_SIZE`, `PTC_TEXTURE_COUNT`, one `<STEM>_TEXTURE<i>` index per exported texture, and one `PTC_OP_<n>` switch (0/1) per node shader. |
| `patachon.c` | Generic runtime: GL function loading, shader compilation, a fullscreen-quad pass executor and every node shader, each wrapped in `#if PTC_OP_<n>`. |
| `patachon_data.h` | The baked byte program (`ptc_data`) and any GLSL Shader node sources. |
| `reference/` | PNG renders of each graph output, for comparing your integration. |

The runtime is the same for every export. Only the header switches and the data change: the exporter records which node shaders the graphs actually use and post-processes the header so unused shaders are stripped by the preprocessor. Texture indices follow the input file order. The graph output comes first (`HIVERSAIRE_07_TEXTURE0`), followed by any material maps it outputs (normal, AO, and so on).

## Using it

```c
#include "patachon.h"

unsigned textures[PTC_TEXTURE_COUNT];
/* A GL 3.3 core context must be current. load resolves GL function names. */
if (patachon_generate(load, textures) != 0) { /* -1 missing function, -2 shader error, -3 bad data */ }
glBindTexture(GL_TEXTURE_2D, textures[HIVERSAIRE_07_TEXTURE0]);
```

- `load` is your GL loader, for example `wglGetProcAddress` or `glfwGetProcAddress`. On Windows, GL 1.1 functions are not returned by `wglGetProcAddress`, so fall back to `GetProcAddress(opengl32)`.
- `patachon.c` does not include any GL headers; it declares the functions it needs. Compile it as its own translation unit.
- The caller owns the returned textures. The runtime deletes all intermediate textures, framebuffers and programs before it returns.
- Textures are RGBA16F (or the format each pass recorded), `PTC_SIZE` square, with linear filtering and clamp-to-edge wrapping.

## Exporting from scripts and tools

- **C API:** `char *pata_export_code(const char *paths_json, const char *out_dir, uint32_t size)` returns a JSON report (free it with `pata_string_free`). `size` 0 means 1024.
- **Python:** `patachon.export_code(["library/Hiversaire_07.json"], "tests/export", 1024)` returns a dict with these keys: `files`, `textures`, `ops`, `size`, `data_bytes`, `shader_bytes`, `texture_slots`, `commands`, `dropped_commands` and `warnings`.
- **Lua:** `patachon.export_code(paths_vector, dir, size)` or `patachon.export_code_json('["a.json"]', dir, size)`; on error, both return `nil, message`.
- **MCP:** the `export_code` tool takes `{ "paths": [...], "output_dir": "tests/export", "size": 1024 }` (output_dir and size are optional) and does not modify the live graph.

Exporting needs a GL context. The C API creates a hidden headless one.

## How it works

1. Each graph is evaluated once in the editor's renderer with a recorder attached. Every node shader pass is captured: program, destination, sources, uniforms and blend state. So are clears, special passes (region bounds, caustics) and image inputs.
2. The recorded passes are compiled: dead passes are removed, texture slots are reused based on liveness, and uniform values are packed as presence masks with nonzero floats only.
3. Image inputs are embedded as RGBA8 data. Live GLSL Shader nodes are embedded as source.
4. The header switches are generated from the set of node shaders that were used.

## Byte format (`ptc_data`)

- **Slot table:**
  - Slot count (u8).
  - Per slot: a flags byte (bits 0–1 format: RGBA8, RGBA16F or RGBA32F; bit 2 means the slot has embedded data), a varint width, a varint height, then RGBA8 data if present.
- **Outputs:** output count (u8), then one slot (u8) per output.
- **Commands,** terminated by 255:
  - `0` draw: op, blend mode, flags, destination, sources, packed floats.
  - `1` surface uniforms.
  - `2` channel mask.
  - `3` GLSL Shader node.
  - `4` region bounds.
  - `5` caustics.
  - `6` clear.

Packed floats come in groups of 8: a presence-mask byte, then the nonzero little-endian f32 values.

## Size and verification

For the two-graph sample in `tests/export` (Hiversaire_07 and granite_00), `patachon.obj` is about 44 KB unoptimized with MSVC, and the data is about 8 KB. Most of the code is shader text for the enabled nodes, so it compresses well with demo packers.

Verified on Windows with a standalone WGL 3.3 core harness. The output is bit-identical to the editor's renders for all 14 library graphs and for all 157 `docs/examples` graphs, which cover every node. macOS has not been verified.
