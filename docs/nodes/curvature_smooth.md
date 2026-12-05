# Curvature Smooth

[All built-in nodes](index.md) · [Material](category-material.md)

Measure normal-map curvature with a wider derivative kernel. Signed curvature has a midgray baseline, with separate convex and concave masks.

![Curvature Smooth node](images/curvature_smooth.png)

**Type:** `curvature_smooth`. **Inputs:** `normal`. **Outputs:** `curvature`, `convexity`, `concavity`.

| Parameter | Type | Default | Description |
| --- | --- | --- | --- |
| `format` | choice | `"OpenGL"` | Choose the convention of the source normal map. DirectX flips decoded Y. Choices: `OpenGL`, `DirectX`. |
| `radius` | number | `4.0` | Spacing between taps in the five-by-five derivative kernel. |
| `strength` | number | `3.0` | Scales the signed estimate before display. |

## Example

[Open the editable example graph](../examples/curvature_smooth.json) in Patachon.

![Example graph for Curvature Smooth](images/curvature_smooth-graph.png)

![Rendered output from Curvature Smooth](images/curvature_smooth-output.png)
