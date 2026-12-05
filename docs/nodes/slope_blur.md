# Slope Blur

[All built-in nodes](index.md) · [Filters](category-filters.md)

Sample the source along the downhill slope of a height map. Average smears; Min erodes and Max expands bright regions.

![Slope Blur node](images/slope_blur.png)

**Type:** `slope_blur`. **Inputs:** `in`, `slope`. **Output:** `out`.

| Parameter | Type | Default | Description |
| --- | --- | --- | --- |
| `mode` | choice | `"Average"` | Choose an alpha-aware average or retain the sample with the lowest or highest covered luminance. Choices: `Average`, `Min`, `Max`. |
| `distance` | number | `12.0` | Maximum distance in pixels along the downhill path. |
| `samples` | number | `12.0` | Number of gradient-following steps. |

## Example

[Open the editable example graph](../examples/slope_blur.json) in Patachon.

![Example graph for Slope Blur](images/slope_blur-graph.png)

![Rendered output from Slope Blur](images/slope_blur-output.png)
