# Normal Sobel

[All built-in nodes](index.md) · [Material](category-material.md)

Convert height to tangent-space normals with a 3x3 Sobel filter.

![Normal Sobel node](images/normal_sobel.png)

**Type:** `normal_sobel`. **Inputs:** `in`. **Output:** `out`.

| Parameter | Type | Default | Description |
| --- | --- | --- | --- |
| `strength` | number | `2.0` | Scales the Sobel height gradient before normalizing. |
| `format` | choice | `"OpenGL"` | DirectX flips the green channel relative to OpenGL. Choices: `OpenGL`, `DirectX`. |

## Example

[Open the editable example graph](../examples/normal_sobel.json) in Patachon.

![Example graph for Normal Sobel](images/normal_sobel-graph.png)

![Rendered output from Normal Sobel](images/normal_sobel-output.png)
