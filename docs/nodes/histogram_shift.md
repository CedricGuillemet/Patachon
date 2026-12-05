# Histogram Shift

[All built-in nodes](index.md) · [Filters](category-filters.md)

Wrap linear luminance around the unit interval without changing alpha.

![Histogram Shift node](images/histogram_shift.png)

**Type:** `histogram_shift`. **Inputs:** `in`. **Output:** `out`.

| Parameter | Type | Default | Description |
| --- | --- | --- | --- |
| `position` | number | `0.0` | Cyclic offset; a full rotation leaves the input luminance unchanged. |

## Example

[Open the editable example graph](../examples/histogram_shift.json) in Patachon.

![Example graph for Histogram Shift](images/histogram_shift-graph.png)

![Rendered output from Histogram Shift](images/histogram_shift-output.png)
