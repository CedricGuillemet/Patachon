# Cell Scatter

[All built-in nodes](index.md) · [Generators](category-generators.md)

Scatter one grayscale shape per cell on a seamless grid. Overlapping shapes combine by maximum height.

![Cell Scatter node](images/cell_scatter.png)

**Type:** `cell_scatter`. **Inputs:** none. **Output:** `out`.

| Parameter | Type | Default | Description |
| --- | --- | --- | --- |
| `profile` | choice | `"Disk"` | Cross-section of each scattered shape. Gaussian fades continuously to black at its radius. Choices: `Disk`, `Diamond`, `Square`, `Gaussian`. |
| `seed` | number | `0.0` | Deterministic lattice seed, rounded to an integer. |
| `scale` | number | `9.0` | Number of lattice cells across the tile, rounded to an integer. |
| `radius` | number | `0.3400000035762787` | Radius of each shape in lattice-cell units. |
| `jitter` | number | `0.75` | How far a center can drift from the middle of its cell. Zero keeps all centers on the grid. |
| `variation` | number | `0.4000000059604645` | Maximum seeded reduction in a shape's peak brightness. |

## Example

[Open the editable example graph](../examples/cell_scatter.json) in Patachon.

![Example graph for Cell Scatter](images/cell_scatter-graph.png)

![Rendered output from Cell Scatter](images/cell_scatter-output.png)
