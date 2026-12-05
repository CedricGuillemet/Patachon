# Dirt and Dust Mask

[All built-in nodes](index.md) · [Material](category-material.md)

Build a dirt mask from ambient occlusion and signed curvature, or a dust mask from ambient occlusion and +Y-facing world normals. White AO means unoccluded; neutral gray curvature is flat. Supply AO and the profile's geometry map.

![Dirt and Dust Mask node](images/deposition_mask.png)

**Type:** `deposition_mask`. **Inputs:** `ao`, `curvature`, `normal`, `variation`, `mask`. **Output:** `out`.

| Parameter | Type | Default | Description |
| --- | --- | --- | --- |
| `profile` | choice | `"Crease dirt"` | Use signed curvature for dirt or an encoded world-space normal for dust. Choices: `Crease dirt`, `Upward dust`. |
| `level` | number | `1.0` | Maximum strength of the output mask. |
| `threshold` | number | `0.0` | Discard weaker deposition and rescale the remaining mask. |
| `occlusion` | number | `0.699999988079071` | How strongly the mask favors dark ambient occlusion. |
| `shape` | number | `1.0` | Strength of concave accumulation and convex rejection for dirt, or upward orientation for dust. |
| `breakup` | number | `0.3499999940395355` | How strongly the optional variation map or internal noise reduces deposition. |
| `scale` | number | `24.0` | Number of internal noise cells per tile edge. |
| `seed` | number | `0.0` | Integer seed for the internal noise. |

## Example

[Open the editable example graph](../examples/deposition_mask.json) in Patachon.

![Example graph for Dirt and Dust Mask](images/deposition_mask-graph.png)

![Rendered output from Dirt and Dust Mask](images/deposition_mask-output.png)
