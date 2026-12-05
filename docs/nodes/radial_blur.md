# Radial Blur

[All built-in nodes](index.md) · [Filters](category-filters.md)

Average the source along a circular arc or a radial zoom path around a configurable center.

![Radial Blur node](images/radial_blur.png)

**Type:** `radial_blur`. **Inputs:** `in`. **Output:** `out`.

| Parameter | Type | Default | Description |
| --- | --- | --- | --- |
| `mode` | choice | `"Spin"` | Spin samples around the center. Zoom samples along the line from the center. Choices: `Spin`, `Zoom`. |
| `center_x` | number | `0.5` | UV coordinate of the blur center. |
| `center_y` | number | `0.5` | UV coordinate of the blur center. |
| `angle` | number | `30.0` | Total blur arc in degrees. |
| `zoom` | number | `0.4000000059604645` | Fraction of the center-to-pixel distance sampled on either side. |
| `samples` | number | `24.0` | Number of taps, rounded to an integer. One tap leaves the source unchanged. |

## Example

[Open the editable example graph](../examples/radial_blur.json) in Patachon.

![Example graph for Radial Blur](images/radial_blur-graph.png)

![Rendered output from Radial Blur](images/radial_blur-output.png)
