# HDR Range Viewer

[All built-in nodes](index.md) · [Filters](category-filters.md)

Show negative source channels in cyan, channels above one in orange, and pixels with both in magenta. In-range pixels are grayscale.

![HDR Range Viewer node](images/hdr_viewer.png)

**Type:** `hdr_viewer`. **Inputs:** `in`. **Output:** `out`.

| Parameter | Type | Default | Description |
| --- | --- | --- | --- |
| `low` | number | `-1.0` | Negative value at which the cyan highlight reaches full intensity. |
| `high` | number | `2.0` | HDR value at which the orange highlight reaches full intensity. |

## Example

[Open the editable example graph](../examples/hdr_viewer.json) in Patachon.

![Example graph for HDR Range Viewer](images/hdr_viewer-graph.png)

![Rendered output from HDR Range Viewer](images/hdr_viewer-output.png)
