# Hue / Saturation / Lightness

[All built-in nodes](index.md) · [Filters](category-filters.md)

Adjust hue, saturation, and lightness in the HSL representation of clamped linear RGB. Preserves alpha.

![Hue / Saturation / Lightness node](images/hsl.png)

**Type:** `hsl`. **Inputs:** `in`. **Output:** `out`.

| Parameter | Type | Default | Description |
| --- | --- | --- | --- |
| `hue` | number | `0.0` | Rotate hue in degrees. |
| `saturation` | number | `1.0` | Scale saturation; zero removes chroma. |
| `lightness` | number | `0.0` | Offset the HSL lightness before converting back to RGB. |

## Example

[Open the editable example graph](../examples/hsl.json) in Patachon.

![Example graph for Hue / Saturation / Lightness](images/hsl-graph.png)

![Rendered output from Hue / Saturation / Lightness](images/hsl-output.png)
