# Cellular Pattern

[All built-in nodes](index.md) · [Generators](category-generators.md)

Generate tileable 2D cells from a seeded Voronoi grid. Use hard or soft walls, or shade each cell with a random grayscale value or the source color sampled at its seed.

![Cellular Pattern node](images/cellular_pattern.png)

**Type:** `cellular_pattern`. **Inputs:** `in`. **Output:** `out`.

| Parameter | Type | Default | Description |
| --- | --- | --- | --- |
| `style` | choice | `"Hard walls"` | Use binary walls, walls with variable feathering, or one flat value per cell. Choices: `Hard walls`, `Soft walls`, `Flat cells`. |
| `scale` | number | `8.0` | Integer number of seed cells per axis. |
| `seed` | number | `0.0` | Seed for the cell layout. |
| `jitter` | number | `0.699999988079071` | Amount of displacement from regular grid centers. |
| `wall` | number | `0.07500000298023224` | Distance from the cell bisector to the edge of the dark wall, in cell units. |
| `softness` | number | `0.09000000357627869` | Maximum feather width for Soft walls, adjusted per cell. |
| `color_seed` | number | `0.0` | Seed offset for flat random values without moving the cell centers. |
| `invert` | boolean | `false` | Replace RGB by one minus RGB after computing the pattern, keeping alpha. |

## Example

[Open the editable example graph](../examples/cellular_pattern.json) in Patachon.

![Example graph for Cellular Pattern](images/cellular_pattern-graph.png)

![Rendered output from Cellular Pattern](images/cellular_pattern-output.png)
