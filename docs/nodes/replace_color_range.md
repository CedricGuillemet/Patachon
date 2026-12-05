# Replace Color Range

[All built-in nodes](index.md) · [Filters](category-filters.md)

Replace colors near a swatch with a feathered OKLab offset, retaining local color variation and alpha.

![Replace Color Range node](images/replace_color_range.png)

**Type:** `replace_color_range`. **Inputs:** `in`. **Output:** `out`.

| Parameter | Type | Default | Description |
| --- | --- | --- | --- |
| `source` | rgb | `[1.0, 0.0, 0.0]` | Reference color for the selection, in linear RGB. |
| `target` | rgb | `[0.0, 1.0, 0.0]` | Color that replaces an exact match. |
| `tolerance` | number | `0.10000000149011612` | OKLab distance over which colors are fully replaced. |
| `fade` | number | `0.07999999821186066` | Additional distance over which replacement fades out. |

## Example

[Open the editable example graph](../examples/replace_color_range.json) in Patachon.

![Example graph for Replace Color Range](images/replace_color_range-graph.png)

![Rendered output from Replace Color Range](images/replace_color_range-output.png)
