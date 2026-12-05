# Mosaic Warp

[All built-in nodes](index.md) · [Filters](category-filters.md)

Facet an image by sampling it uphill in a luminance driver. Nearby pixels can converge on the same ridge or peak. With no driver connected it uses the source image.

![Mosaic Warp node](images/mosaic_warp.png)

**Type:** `mosaic_warp`. **Inputs:** `in`, `driver`. **Output:** `out`.

| Parameter | Type | Default | Description |
| --- | --- | --- | --- |
| `radius` | number | `24.0` | Maximum search distance from the original pixel. |
| `steps` | number | `8.0` | Number of uphill search steps, rounded to an integer. Zero disables the warp. |
| `strength` | number | `1.0` | Scale the displacement toward the selected location before sampling the source. |

## Example

[Open the editable example graph](../examples/mosaic_warp.json) in Patachon.

![Example graph for Mosaic Warp](images/mosaic_warp-graph.png)

![Rendered output from Mosaic Warp](images/mosaic_warp-output.png)
