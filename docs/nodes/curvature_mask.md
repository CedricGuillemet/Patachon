# Curvature Mask

[All built-in nodes](index.md) · [Material](category-material.md)

Select convex edges for wear or concave creases for dirt from a signed grayscale curvature map. Neutral gray is flat. Optionally break up the selection with tileable noise or a custom variation map.

![Curvature Mask node](images/curvature_mask.png)

**Type:** `curvature_mask`. **Inputs:** `curvature`, `variation`, `mask`. **Output:** `out`.

| Parameter | Type | Default | Description |
| --- | --- | --- | --- |
| `convex` | number | `1.0` | Maximum mask strength above neutral gray. |
| `convex_threshold` | number | `0.1599999964237213` | Minimum curvature magnitude on this side, on a scale where neutral gray is zero. |
| `convex_softness` | number | `0.15000000596046448` | Width of the transition after the threshold, in normalized curvature units. |
| `concave` | number | `0.0` | Maximum mask strength below neutral gray. |
| `concave_threshold` | number | `0.1599999964237213` | Minimum curvature magnitude on this side, on a scale where neutral gray is zero. |
| `concave_softness` | number | `0.15000000596046448` | Width of the transition after the threshold, in normalized curvature units. |
| `breakup` | number | `0.0` | How strongly the custom variation input or internal noise reduces the selected mask. |
| `scale` | number | `16.0` | Number of internal noise cells per tile edge. |
| `seed` | number | `0.0` | Integer seed for the internal noise. |

## Example

[Open the editable example graph](../examples/curvature_mask.json) in Patachon.

![Example graph for Curvature Mask](images/curvature_mask-graph.png)

![Rendered output from Curvature Mask](images/curvature_mask-output.png)
