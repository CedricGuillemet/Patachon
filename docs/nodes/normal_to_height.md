# Normal to Height

[All built-in nodes](index.md) · [Material](category-material.md)

Recover an approximate seamless height field from tangent-space normals. The periodic GPU solver cannot recover constant slope or absolute height, and ignores backward-facing vectors.

![Normal to Height node](images/normal_to_height.png)

**Type:** `normal_to_height`. **Inputs:** `normal`. **Output:** `out`.

| Parameter | Type | Default | Description |
| --- | --- | --- | --- |
| `format` | choice | `"OpenGL"` | DirectX stores the opposite sign in green relative to OpenGL. Choices: `OpenGL`, `DirectX`. |
| `balance` | number | `0.5` | At 0.5 preserve all recovered frequencies; below favors broad relief, above favors fine detail. |
| `strength` | number | `1.0` | Amplitude about midgray, applied after optional normalization. |
| `normalize` | choice | `"Preserve relative depth"` | Preserve relative depth around midgray, or stretch the reconstructed range to fill 0-1. Choices: `Preserve relative depth`, `Normalize to 0-1`. |

## Example

[Open the editable example graph](../examples/normal_to_height.json) in Patachon.

![Example graph for Normal to Height](images/normal_to_height-graph.png)

![Rendered output from Normal to Height](images/normal_to_height-output.png)
