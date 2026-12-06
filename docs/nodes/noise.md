# Noise

[All built-in nodes](index.md) · [Generators](category-generators.md)

Generate seeded procedural grayscale noise, optionally summed over octaves.

![Noise node](images/noise.png)

**Type:** `noise`. **Inputs:** none. **Output:** `out`.

| Parameter | Type | Default | Description |
| --- | --- | --- | --- |
| `noise` | choice | `"Simplex"` | Noise family. Worley modes measure distances to nearby cell features. Choices: `Value`, `Perlin`, `Simplex`, `Worley F1`, `Worley F2`, `Worley Edge`, `White`. |
| `seed` | number | `0.0` | Integer seed selecting a reproducible noise pattern. |
| `scale` | number | `7.0` | Base frequency: higher values create smaller details. |
| `octaves` | number | `4.0` | Number of frequency bands, except for single-band white noise. |

## Example

[Open the editable example graph](../examples/noise.json) in Patachon.

![Example graph for Noise](images/noise-graph.png)

![Rendered output from Noise](images/noise-output.png)
