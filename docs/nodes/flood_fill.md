# Flood Fill

[All built-in nodes](index.md) · [Filters](category-filters.md)

Label connected regions of a mask on the GPU. R and G encode a stable anchor coordinate; alpha marks the foreground. Wire the result directly to a Region node.

![Flood Fill node](images/flood_fill.png)

**Type:** `flood_fill`. **Inputs:** `in`. **Output:** `out`.

| Parameter | Type | Default | Description |
| --- | --- | --- | --- |
| `threshold` | number | `0.5` | Threshold for covered luminance. Zero coverage is always background. |
| `connectivity` | choice | `"Edges"` | Whether diagonally touching pixels count as connected. Choices: `Edges`, `Edges and corners`. |

## Example

[Open the editable example graph](../examples/flood_fill.json) in Patachon.

![Example graph for Flood Fill](images/flood_fill-graph.png)

![Rendered output from Flood Fill](images/flood_fill-output.png)
