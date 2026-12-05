# 3D Cellular Noise

[All built-in nodes](index.md) · [Generators](category-generators.md)

Evaluate 3D Voronoi and Worley cell distances using XYZ from Position RGB or a planar UV slice. Supports multiple octaves.

![3D Cellular Noise node](images/volume_cells.png)

**Type:** `volume_cells`. **Inputs:** `position`. **Output:** `out`.

| Parameter | Type | Default | Description |
| --- | --- | --- | --- |
| `style` | choice | `"Nearest"` | Show the nearest distance F1, second-nearest distance F2, gap F2 - F1, border, random cell ID, product F1 * F2, or ratio F1 / F2. Choices: `Nearest`, `Second`, `Gap`, `Border`, `Cell ID`, `Product`, `Ratio`. |
| `metric` | choice | `"Euclidean"` | Measure distance using straight-line, city-block, or maximum-axis distance. Choices: `Euclidean`, `Manhattan`, `Chebyshev`. |
| `scale` | number | `6.0` | Base frequency in cells per position unit. |
| `seed` | number | `0.0` | Integer seed for the lattice hash. |
| `octaves` | number | `1.0` | Number of frequency layers, rounded to an integer. |
| `gain` | number | `0.5` | Weight multiplier of each consecutive octave. |
| `lacunarity` | number | `2.0` | Frequency multiplier of each consecutive octave. |
| `jitter` | number | `0.800000011920929` | Maximum displacement of Voronoi seeds within their lattice cells. |
| `border` | number | `0.07999999821186066` | Distance-gap threshold for the Border style. |
| `invert` | boolean | `false` | Replace RGB by one minus RGB after computing the pattern, keeping alpha. |
| `size` | vector3 | `[1.0, 1.0, 1.0]` | Signed coordinate multipliers applied independently to X, Y and Z. |
| `offset` | vector3 | `[0.0, 0.0, 0.0]` | Shift the sampled XYZ coordinates before applying frequency. |
| `slice` | number | `0.5` | Z coordinate of the UV slice when Position is not connected. |

## Example

[Open the editable example graph](../examples/volume_cells.json) in Patachon.

![Example graph for 3D Cellular Noise](images/volume_cells-graph.png)

![Rendered output from 3D Cellular Noise](images/volume_cells-output.png)
