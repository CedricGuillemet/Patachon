# Fractal Noise

[All built-in nodes](index.md) · [Generators](category-generators.md)

Generate a seamless grayscale octave stack using sum, cloud, or ridged profiles.

![Fractal Noise node](images/fractal_noise.png)

**Type:** `fractal_noise`. **Inputs:** none. **Output:** `out`.

| Parameter | Type | Default | Description |
| --- | --- | --- | --- |
| `profile` | choice | `"Fractal Sum"` | Fractal Sum blends value noise. Clouds blends gradient noise with a soft contrast curve. Ridged emphasizes gradients near zero. Choices: `Fractal Sum`, `Clouds`, `Ridged`. |
| `seed` | number | `0.0` | Deterministic lattice seed, rounded to an integer. |
| `scale` | number | `5.0` | Number of lattice cells across the tile, rounded to an integer. |
| `octaves` | number | `5.0` | Number of frequency bands, rounded to an integer. |
| `gain` | number | `0.550000011920929` | Amplitude multiplier per successive band. Zero keeps only the first band. |
| `lacunarity` | number | `2.0` | Frequency multiplier per band, rounded to an integer so each band tiles. |

## Example

[Open the editable example graph](../examples/fractal_noise.json) in Patachon.

![Example graph for Fractal Noise](images/fractal_noise-graph.png)

![Rendered output from Fractal Noise](images/fractal_noise-output.png)
