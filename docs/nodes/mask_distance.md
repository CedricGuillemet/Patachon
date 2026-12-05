# Mask Distance

[All built-in nodes](index.md) · [Filters](category-filters.md)

Estimate the signed distance to a thresholded mask's edge on the GPU. Midgray is the edge, positive distance is inside, and negative is outside.

![Mask Distance node](images/mask_distance.png)

**Type:** `mask_distance`. **Inputs:** `in`. **Output:** `out`.

| Parameter | Type | Default | Description |
| --- | --- | --- | --- |
| `threshold` | number | `0.5` | Minimum alpha-weighted luminance classified as inside the mask. |
| `radius` | number | `24.0` | Distances at or beyond this pixel radius saturate at black or white. |

## Example

[Open the editable example graph](../examples/mask_distance.json) in Patachon.

![Example graph for Mask Distance](images/mask_distance-graph.png)

![Rendered output from Mask Distance](images/mask_distance-output.png)
