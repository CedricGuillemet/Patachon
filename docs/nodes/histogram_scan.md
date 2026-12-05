# Histogram Scan

[All built-in nodes](index.md) · [Filters](category-filters.md)

Grow or shrink a luminance mask with an adjustable transition. Connected maps replace the position and contrast controls per pixel.

![Histogram Scan node](images/histogram_scan.png)

**Type:** `histogram_scan`. **Inputs:** `in`, `position_map`, `contrast_map`. **Output:** `out`.

| Parameter | Type | Default | Description |
| --- | --- | --- | --- |
| `position` | number | `0.5` | Grow the white region; a wired position map overrides this value. |
| `contrast` | number | `0.5` | Narrow the transition; a wired contrast map overrides this value. |
| `invert` | boolean | `false` | Invert the resulting grayscale mask. |

## Example

[Open the editable example graph](../examples/histogram_scan.json) in Patachon.

![Example graph for Histogram Scan](images/histogram_scan-graph.png)

![Rendered output from Histogram Scan](images/histogram_scan-output.png)
