# Edge Detect

[All built-in nodes](index.md) · [Filters](category-filters.md)

Find edges in alpha-weighted luminance with a Sobel filter, preserving alpha.

![Edge Detect node](images/edge_detect.png)

**Type:** `edge_detect`. **Inputs:** `in`. **Output:** `out`.

| Parameter | Type | Default | Description |
| --- | --- | --- | --- |
| `radius` | number | `1.0` | Distance to neighboring samples in texture pixels. |
| `strength` | number | `1.0` | Multiplier applied to the Sobel gradient magnitude. |

## Example

[Open the editable example graph](../examples/edge_detect.json) in Patachon.

![Example graph for Edge Detect](images/edge_detect-graph.png)

![Rendered output from Edge Detect](images/edge_detect-output.png)
