# Histogram Select

[All built-in nodes](index.md) · [Filters](category-filters.md)

Select a band of luminance with adjustable edge softness.

![Histogram Select node](images/histogram_select.png)

**Type:** `histogram_select`. **Inputs:** `in`. **Output:** `out`.

| Parameter | Type | Default | Description |
| --- | --- | --- | --- |
| `position` | number | `0.5` | Center of the selected luminance band. |
| `range` | number | `0.5` | Full width of the selected luminance band. |
| `contrast` | number | `0.5` | Sharpen the boundaries of the selected band. |

## Example

[Open the editable example graph](../examples/histogram_select.json) in Patachon.

![Example graph for Histogram Select](images/histogram_select-graph.png)

![Rendered output from Histogram Select](images/histogram_select-output.png)
