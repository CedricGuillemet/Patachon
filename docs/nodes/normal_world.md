# Height to Normal (World Units)

[All built-in nodes](index.md) · [Material](category-material.md)

Use physical surface dimensions and relief depth to derive the normals of a height field.

![Height to Normal (World Units) node](images/normal_world.png)

**Type:** `normal_world`. **Inputs:** `height`. **Output:** `out`.

| Parameter | Type | Default | Description |
| --- | --- | --- | --- |
| `width` | number | `25.0` | Physical extent of the texture along that axis in centimeters. |
| `height` | number | `25.0` | Physical extent of the texture along that axis in centimeters. |
| `depth` | number | `2.5` | Centimeters between height values zero and one. |
| `sampling` | choice | `"Central"` | Central uses four neighbors; Sobel adds diagonal taps to smooth the derivative. Choices: `Central`, `Sobel`. |
| `format` | choice | `"OpenGL"` | DirectX stores the opposite sign in green relative to OpenGL. Choices: `OpenGL`, `DirectX`. |

## Example

[Open the editable example graph](../examples/normal_world.json) in Patachon.

![Example graph for Height to Normal (World Units)](images/normal_world-graph.png)

![Rendered output from Height to Normal (World Units)](images/normal_world-output.png)
