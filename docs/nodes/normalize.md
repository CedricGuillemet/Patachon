# Normalize

[All built-in nodes](index.md) · [Material](category-material.md)

Convert a grayscale height map to an OpenGL tangent-space normal map (+X right, +Y up, +Z out).

![Normalize node](images/normalize.png)

**Type:** `normalize`. **Inputs:** `in`. **Output:** `out`.

| Parameter | Type | Default | Description |
| --- | --- | --- | --- |
| `strength` | number | `1.0` | Scales the height gradient before encoding the normal. |

## Example

[Open the editable example graph](../examples/normalize.json) in Patachon.

![Example graph for Normalize](images/normalize-graph.png)

![Rendered output from Normalize](images/normalize-output.png)
