# Vector Warp

[All built-in nodes](index.md) · [Transforms](category-transforms.md)

Sample the source at an offset from the vector map's signed RG channels. Clamp gives a non-tiling vector morph.

![Vector Warp node](images/vector_warp.png)

**Type:** `vector_warp`. **Inputs:** `in`, `vector`. **Output:** `out`.

| Parameter | Type | Default | Description |
| --- | --- | --- | --- |
| `amount` | number | `0.10000000149011612` | UV displacement at full channel magnitude. Middle gray is neutral. |
| `format` | choice | `"OpenGL"` | DirectX interprets green in the opposite direction from OpenGL. Choices: `OpenGL`, `DirectX`. |
| `boundary` | choice | `"Repeat"` | How source coordinates outside the texture are sampled. Choices: `Repeat`, `Clamp`. |

## Example

[Open the editable example graph](../examples/vector_warp.json) in Patachon.

![Example graph for Vector Warp](images/vector_warp-graph.png)

![Rendered output from Vector Warp](images/vector_warp-output.png)
