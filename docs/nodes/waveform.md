# Waveform

[All built-in nodes](index.md) · [Generators](category-generators.md)

Draw a sampled waveform from value noise, a cosine or a grayscale signal texture. Each sample controls the height of one stamp.

![Waveform node](images/waveform.png)

**Type:** `waveform`. **Inputs:** `signal`. **Output:** `out`.

| Parameter | Type | Default | Description |
| --- | --- | --- | --- |
| `source` | choice | `"Value noise"` | Choose procedural noise, cosine, or luminance sampled along the signal input's middle row. Choices: `Value noise`, `Cosine`, `Signal map`. |
| `samples` | number | `48.0` | Integer number of stamped columns. |
| `frequency` | number | `4.0` | Integer number of cycles or noise cells across the image; ignored for Signal map. |
| `phase` | number | `0.0` | Shift the signal horizontally; one repeats the same waveform. |
| `minimum` | number | `0.05999999865889549` | Height range in UV units; swapped automatically if reversed. |
| `maximum` | number | `0.8199999928474426` | Height range in UV units; swapped automatically if reversed. |
| `roughness` | number | `0.0` | Mix in an independent random height per column. |
| `seed` | number | `0.0` | Integer seed for the deterministic noise. |
| `alignment` | choice | `"Centered"` | Center stamps vertically or start them at the bottom of the image. Choices: `Centered`, `Bottom`. |
| `stamp` | choice | `"Bar"` | Silhouette drawn in each column. Choices: `Bar`, `Ellipse`, `Diamond`. |
| `fill` | number | `0.8500000238418579` | Fraction of each column occupied by its stamp. |

## Example

[Open the editable example graph](../examples/waveform.json) in Patachon.

![Example graph for Waveform](images/waveform-graph.png)

![Rendered output from Waveform](images/waveform-output.png)
