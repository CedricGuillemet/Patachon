# Height Normal Blend

[All built-in nodes](index.md) · [Material](category-material.md)

Convert the height input to detail normals and reorient them to the input normal map.

![Height Normal Blend node](images/height_normal_blend.png)

**Type:** `height_normal_blend`. **Inputs:** `normal`, `height`. **Output:** `out`.

| Parameter | Type | Default | Description |
| --- | --- | --- | --- |
| `strength` | number | `1.0` | Scales the slope derived from the height input before reorientation. |
| `format` | choice | `"OpenGL"` | DirectX stores the opposite sign in green relative to OpenGL. Choices: `OpenGL`, `DirectX`. |

## Example

[Open the editable example graph](../examples/height_normal_blend.json) in Patachon.

![Example graph for Height Normal Blend](images/height_normal_blend-graph.png)

![Rendered output from Height Normal Blend](images/height_normal_blend-output.png)
