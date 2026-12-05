# Grayscale

[All built-in nodes](index.md) · [Filters](category-filters.md)

Convert linear RGB using the selected grayscale algorithm, preserving alpha.

![Grayscale node](images/grayscale.png)

**Type:** `grayscale`. **Inputs:** `in`. **Output:** `out`.

| Parameter | Type | Default | Description |
| --- | --- | --- | --- |
| `mode` | choice | `"Luma"` | Rec. 709 luminance, HSL lightness, arithmetic mean, or the brightest/darkest channel. Choices: `Luma`, `Desaturation`, `Average`, `Max`, `Min`. |

## Example

[Open the editable example graph](../examples/grayscale.json) in Patachon.

![Example graph for Grayscale](images/grayscale-graph.png)

![Rendered output from Grayscale](images/grayscale-output.png)
