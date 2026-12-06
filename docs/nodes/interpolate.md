# Interpolate

[All built-in nodes](index.md) · [Compositing](category-compositing.md)

Interpolate two colors in the selected color space. A connected mask overrides the factor.

![Interpolate node](images/interpolate.png)

**Type:** `interpolate`. **Inputs:** `a`, `b`, `mask`. **Output:** `out`.

| Parameter | Type | Default | Description |
| --- | --- | --- | --- |
| `space` | choice | `"Linear RGB"` | Color space in which interpolation is performed; alpha is always linear. Choices: `Linear RGB`, `sRGB`, `Oklab`, `HSV`. |
| `factor` | number | `0.5` | Amount of B, from zero (A) to one (B), when no mask is connected. |

## Example

[Open the editable example graph](../examples/interpolate.json) in Patachon.

![Example graph for Interpolate](images/interpolate-graph.png)

![Rendered output from Interpolate](images/interpolate-output.png)
