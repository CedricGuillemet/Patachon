# Brick

[All built-in nodes](index.md) · [Generators](category-generators.md)

Generate an opaque grayscale brick height map with recessed mortar.

![Brick node](images/brick.png)

**Type:** `brick`. **Inputs:** none. **Output:** `out`.

| Parameter | Type | Default | Description |
| --- | --- | --- | --- |
| `pattern` | choice | `"Staggered"` | Staggered shifts alternate rows by half a brick; Stacked aligns their joints. Use an even row count for vertically seamless Staggered tiling. Choices: `Staggered`, `Stacked`. |
| `columns` | number | `4.0` | Horizontal cell count, rounded to the nearest integer. |
| `rows` | number | `8.0` | Vertical cell count, rounded to the nearest integer. |
| `mortar` | number | `0.07999999821186066` | Gap width as a fraction of each cell dimension. |
| `bevel` | number | `0.054999999701976776` | Inward height transition as a fraction of a cell dimension. |

## Example

[Open the editable example graph](../examples/brick.json) in Patachon.

![Example graph for Brick](images/brick-graph.png)

![Rendered output from Brick](images/brick-output.png)
