# Normal Transform

[All built-in nodes](index.md) · [Material](category-material.md)

Translate, rotate, and rescale a normal texture. Transform the vectors by the inverse transpose so relief slopes remain correct.

![Normal Transform node](images/normal_transform.png)

**Type:** `normal_transform`. **Inputs:** `in`. **Output:** `out`.

| Parameter | Type | Default | Description |
| --- | --- | --- | --- |
| `x` | number | `0.0` | Translation in UV units. |
| `y` | number | `0.0` | Translation in UV units. |
| `angle` | number | `0.0` | Counterclockwise rotation of both the image and the normals. |
| `scale_x` | number | `1.0` | Image scale; stretching an axis makes relief slopes shallower along it. |
| `scale_y` | number | `1.0` | Image scale; stretching an axis makes relief slopes shallower along it. |
| `format` | choice | `"OpenGL"` | DirectX stores the opposite sign in green relative to OpenGL. Choices: `OpenGL`, `DirectX`. |

## Example

[Open the editable example graph](../examples/normal_transform.json) in Patachon.

![Example graph for Normal Transform](images/normal_transform-graph.png)

![Rendered output from Normal Transform](images/normal_transform-output.png)
