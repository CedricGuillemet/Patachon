# Color Space

[All built-in nodes](index.md) · [Filters](category-filters.md)

Apply the sRGB transfer function or its inverse to RGB, preserving alpha. This does not change texture metadata.

![Color Space node](images/color_space.png)

**Type:** `color_space`. **Inputs:** `in`. **Output:** `out`.

| Parameter | Type | Default | Description |
| --- | --- | --- | --- |
| `direction` | choice | `"sRGB to linear"` | Decode sRGB-encoded values for filtering, or encode linear RGB for output. Choices: `sRGB to linear`, `Linear to sRGB`. |

## Example

[Open the editable example graph](../examples/color_space.json) in Patachon.

![Example graph for Color Space](images/color_space-graph.png)

![Rendered output from Color Space](images/color_space-output.png)
