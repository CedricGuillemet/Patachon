# Compact material export and C runtime (design)

The editor milestone does not export a binary file or ship a C runtime. JSON remains the editable source of truth. Binary export will flatten composites and pinned published definitions, mark the selected material output, prune unreachable passes, and write the remaining passes in topological order. Unknown nodes or parameters that affect the output, missing required connections, recursion, and unsupported backend features must cause explicit export failures.

## Wire format

The fixed header is 12 bytes: ASCII `PTCH`, an unsigned little-endian 16-bit format major (initially 1), a 16-bit required feature mask (initially 0), and a 32-bit little-endian payload length. The payload begins with unsigned LEB128 width, height, pass count, and output index. Indices are zero-based. Each record then contains a one-byte opcode, an unsigned LEB128 record length, and that opcode's operands in a fixed versioned order. Use the low opcodes for the initial registry:

| Opcode | Pass | Operands (after opcode and length) |
|---|---|---|
| 1 | Rectangle | Width, height, center X/Y, corner radius, softness |
| 2 | Sphere generator | Radius, center X/Y, height, light angle, shading |
| 3 | Solid Color | Linear RGBA |
| 4 | Threshold | Source, level, smoothness |
| 5 | Layers | Blend mode byte, layer count, ordered pairs of source and opacity |
| 6 | Noise | Mode byte, seed, scale, octave count |
| 7 | Blur | Source, mode byte, radius, angle |
| 8 | Multiply | Base and top source |
| 9 | Interpolate | A, B and optional mask sources, mode byte, factor |

Encode source references as unsigned LEB128 (0 for absent, otherwise earlier pass index + 1). Counts, seed and octaves use unsigned LEB128. Parameters use bounded normalized unsigned LEB128 codes: round to the nearest 16-bit step across the v1 parameter's semantic min/max; the exporter and runtime must freeze those bounds and mode ordinals separately from future UI defaults. Zero-length or trailing records, noncanonical/overflowing varints, forward references, invalid opcodes, unsupported feature bits, oversized dimensions or pass counts, and a mismatched payload length are errors. No strings, editor positions, original graph IDs, or definition names are serialized. New incompatible operands require a new opcode or format major.

## Runtime contract

Proposed public API: a single `.h`/`.c` with `patachon_generate(blob, size, out_tex)` returning a status. The caller supplies a current GL context, loaded GL functions, and a non-null output pointer. On success it owns the returned GL texture and deletes it in that context; on failure the output is zero and all temporary resources are released. Decode and validate the complete blob before creating GPU resources. Restore caller framebuffer, viewport, program, active texture and bindings, vertex state, and blend/depth/scissor state on return.

Desktop GL 3.3 core renders linear straight-alpha RGBA16F with clamp-to-edge sampling. GLES 2 is a separate capability target: test extensions for renderable/filterable half-float, and either use an explicitly advertised lower-precision profile or fail. Share editor shader math where possible, but adapt GLSL syntax, vertex buffers, shader loops, and the integer noise hash for the ES target; publish tolerance and golden-image tests for any backend-specific differences. Schedule single-use intermediates with a last-consumer table; recycle compatible textures only after their last read and never sample from a destination currently attached to the FBO.
