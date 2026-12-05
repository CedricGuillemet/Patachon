# Fractal Noise

[All built-in nodes](index.md) · [Generators](category-generators.md)

Generate tileable grayscale octave stacks with sum, cloud and ridge profiles. Offset the tile or drive the disorder phase to animate the octaves.

![Fractal Noise node](images/fractal_noise.png)

**Type:** `fractal_noise`. **Inputs:** none. **Output:** `out`.

| Parameter | Type | Default | Description |
| --- | --- | --- | --- |
| `profile` | choice | `"Fractal Sum"` | Fractal Sum blends value noise. Clouds blends soft gradient noise. Ridged brightens zero crossings. Billowed Clouds folds Gaussian noise, and Turbulent Clouds folds gradient noise. Choices: `Fractal Sum`, `Clouds`, `Ridged`, `Billowed Clouds`, `Turbulent Clouds`. |
| `seed` | number | `0.0` | Deterministic lattice seed, rounded to an integer. |
| `scale` | number | `5.0` | Number of lattice cells across the tile, rounded to an integer. |
| `octaves` | number | `5.0` | Number of frequency bands, rounded to an integer. |
| `gain` | number | `0.550000011920929` | Amplitude multiplier per successive band. Zero keeps only the first band. |
| `lacunarity` | number | `2.0` | Frequency multiplier per band, rounded to an integer so each band tiles. |
| `offset_x` | number | `0.0` | Shift the sample position in UV units. Integer offsets repeat the same tile. |
| `offset_y` | number | `0.0` | Shift the sample position in UV units. Integer offsets repeat the same tile. |
| `disorder` | number | `0.0` | Amount each octave travels, in lattice cells. Zero disables phase motion. |
| `phase` | number | `0.0` | Position around the looping disorder path. Zero and one produce the same image. |
| `anisotropy` | number | `0.0` | Suppress motion perpendicular to the disorder direction. One restricts motion to that axis. |
| `angle` | number | `0.0` | Direction of the disorder motion in degrees from positive U. |

## Example

[Open the editable example graph](../examples/fractal_noise.json) in Patachon.

![Example graph for Fractal Noise](images/fractal_noise-graph.png)

![Rendered output from Fractal Noise](images/fractal_noise-output.png)
