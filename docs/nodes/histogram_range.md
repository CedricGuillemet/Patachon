# Histogram Range

[All built-in nodes](index.md) · [Filters](category-filters.md)

Compress linear luminance into a movable grayscale interval.

![Histogram Range node](images/histogram_range.png)

**Type:** `histogram_range`. **Inputs:** `in`. **Output:** `out`.

| Parameter | Type | Default | Description |
| --- | --- | --- | --- |
| `position` | number | `0.5` | Place the compressed interval between black and white. |
| `range` | number | `1.0` | Width of the output interval; one leaves the full range. |

## Example

[Open the editable example graph](../examples/histogram_range.json) in Patachon.

![Example graph for Histogram Range](images/histogram_range-graph.png)

![Rendered output from Histogram Range](images/histogram_range-output.png)
