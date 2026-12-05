# 3D Noise

[All built-in nodes](index.md) · [Generators](category-generators.md)

Layer Perlin, simplex, or ridged noise in XYZ space. Position RGB provides XYZ; an unwired position uses a planar UV slice.

![3D Noise node](images/volume_noise.png)

**Type:** `volume_noise`. **Inputs:** `position`. **Output:** `out`.

| Parameter | Type | Default | Description |
| --- | --- | --- | --- |
| `basis` | choice | `"Perlin"` | Select cubic lattice gradients, tetrahedral simplex gradients, or folded Perlin ridges. Choices: `Perlin`, `Simplex`, `Ridged`. |
| `scale` | number | `5.0` | Base frequency in cells per position unit. |
| `seed` | number | `0.0` | Integer seed for the lattice hash. |
| `octaves` | number | `3.0` | Number of frequency layers, rounded to an integer. |
| `gain` | number | `0.5` | Weight multiplier of each consecutive octave. |
| `lacunarity` | number | `2.0` | Frequency multiplier of each consecutive octave. |
| `size` | vector3 | `[1.0, 1.0, 1.0]` | Signed coordinate multipliers applied independently to X, Y and Z. |
| `offset` | vector3 | `[0.0, 0.0, 0.0]` | Shift the sampled XYZ coordinates before applying frequency. |
| `slice` | number | `0.5` | Z coordinate of the UV slice when Position is not connected. |

## Example

[Open the editable example graph](../examples/volume_noise.json) in Patachon.

![Example graph for 3D Noise](images/volume_noise-graph.png)

![Rendered output from 3D Noise](images/volume_noise-output.png)
