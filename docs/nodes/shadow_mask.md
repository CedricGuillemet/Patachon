# Shadow Mask

[All built-in nodes](index.md) · [Filters](category-filters.md)

Generate only the opaque grayscale shadow mask from an alpha-weighted luminance silhouette. The shifted shadow can have hard or soft edges and is clipped at the image boundary.

![Shadow Mask node](images/shadow_mask.png)

**Type:** `shadow_mask`. **Inputs:** `in`. **Output:** `out`.

| Parameter | Type | Default | Description |
| --- | --- | --- | --- |
| `distance` | number | `24.0` | Move the shadow by this many pixels, rounded to whole-pixel offsets. |
| `angle` | number | `-45.0` | Direction of the shadow offset in degrees. Zero points right; positive turns upward. |
| `softness` | number | `8.0` | Distance beyond the shifted silhouette over which the mask fades to black. Zero gives a hard edge. |
| `threshold` | number | `0.5` | Minimum covered luminance counted as part of the silhouette. |

## Example

[Open the editable example graph](../examples/shadow_mask.json) in Patachon.

![Example graph for Shadow Mask](images/shadow_mask-graph.png)

![Rendered output from Shadow Mask](images/shadow_mask-output.png)
