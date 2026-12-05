# Diffusion

[All built-in nodes](index.md) · [Filters](category-filters.md)

Spread masked values into uncovered pixels with a multiscale GPU diffusion. White mask pixels, or covered input alpha when unconnected, fix the source values; unreached pixels are transparent.

![Diffusion node](images/diffusion.png)

**Type:** `diffusion`. **Inputs:** `in`, `mask`, `intensity`. **Output:** `out`.

| Parameter | Type | Default | Description |
| --- | --- | --- | --- |
| `mode` | choice | `"Color"` | Work in RGB, luminance, RG coordinates, wrapped RG coordinates, or normalized tangent-space vectors. Choices: `Color`, `Grayscale`, `UV`, `Periodic UV`, `Normal`. |
| `iterations` | number | `24.0` | Number of passes for propagation and smoothing. |
| `distance` | number | `0.5` | Maximum path length in texture widths, scaled by the optional intensity map at each target. |

## Example

[Open the editable example graph](../examples/diffusion.json) in Patachon.

![Example graph for Diffusion](images/diffusion-graph.png)

![Rendered output from Diffusion](images/diffusion-output.png)
