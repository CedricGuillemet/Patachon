# Normal Vector Rotation

[All built-in nodes](index.md) · [Material](category-material.md)

Rotate normal vectors in tangent space without moving their texels.

![Normal Vector Rotation node](images/normal_rotate.png)

**Type:** `normal_rotate`. **Inputs:** `normal`, `rotation_map`. **Output:** `out`.

| Parameter | Type | Default | Description |
| --- | --- | --- | --- |
| `angle` | number | `90.0` | Counterclockwise angle; the optional rotation map modulates it by covered luminance. |
| `format` | choice | `"OpenGL"` | DirectX stores the opposite sign in green relative to OpenGL. Choices: `OpenGL`, `DirectX`. |

## Example

[Open the editable example graph](../examples/normal_rotate.json) in Patachon.

![Example graph for Normal Vector Rotation](images/normal_rotate-graph.png)

![Rendered output from Normal Vector Rotation](images/normal_rotate-output.png)
