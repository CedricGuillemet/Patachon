# Curvature

[All built-in nodes](index.md) · [Material](category-material.md)

Estimate curvature from a tangent-space normal map. Flat areas are midgray; convex areas are lighter and concave areas are darker.

![Curvature node](images/curvature.png)

**Type:** `curvature`. **Inputs:** `normal`. **Output:** `out`.

| Parameter | Type | Default | Description |
| --- | --- | --- | --- |
| `kernel` | choice | `"Central"` | Central uses four taps; Sobel smooths across each derivative axis. Choices: `Central`, `Sobel`. |
| `format` | choice | `"OpenGL"` | DirectX flips the green component before evaluating curvature. Choices: `OpenGL`, `DirectX`. |
| `radius` | number | `1.0` | Distance in pixels between the center and its neighboring samples. |
| `strength` | number | `2.0` | Contrast of the signed curvature around midgray. |

## Example

[Open the editable example graph](../examples/curvature.json) in Patachon.

![Example graph for Curvature](images/curvature-graph.png)

![Rendered output from Curvature](images/curvature-output.png)
