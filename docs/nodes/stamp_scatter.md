# Stamp Scatter

[All built-in nodes](index.md) · [Generators](category-generators.md)

Scatter one or two stamp images on a seamless seeded grid and alpha-composite overlaps. The instances and uv outputs describe the topmost visible stamp at each pixel.

![Stamp Scatter node](images/stamp_scatter.png)

**Type:** `stamp_scatter`. **Inputs:** `pattern_a`, `pattern_b`, `mask`. **Outputs:** `out`, `instances`, `uv`.

| Parameter | Type | Default | Description |
| --- | --- | --- | --- |
| `columns` | number | `9.0` | Coverage multiplier for this input layer. |
| `rows` | number | `9.0` | Coverage multiplier for this input layer. |
| `seed` | number | `0.0` | Coverage multiplier for this input layer. |
| `size` | number | `0.8399999737739563` | Stamp width in grid cells before size variation. |
| `jitter` | number | `0.7300000190734863` | At full strength, move each stamp up to half a cell along each axis. |
| `size_variation` | number | `0.3499999940395355` | How much a random stamp can shrink. |
| `angle` | number | `0.0` | Counterclockwise stamp rotation in degrees. |
| `rotation_variation` | number | `140.0` | Maximum random deviation from the base rotation in degrees. |
| `density` | number | `1.0` | Chance to place each stamp, multiplied by the optional mask at the cell center. |
| `pattern_mix` | number | `0.5` | Chance to use the second pattern when it is connected. An unconnected pattern A uses a disk. |
| `tint_variation` | number | `0.0` | Maximum random darkening of each stamp. |
| `coverage` | choice | `"Alpha"` | Alpha preserves stamp RGB. Luminance turns brightness times alpha into a white stamp's coverage. Choices: `Alpha`, `Luminance`. |

## Example

[Open the editable example graph](../examples/stamp_scatter.json) in Patachon.

![Example graph for Stamp Scatter](images/stamp_scatter-graph.png)

![Rendered output from Stamp Scatter](images/stamp_scatter-output.png)
