# Triangle Grid

[All built-in nodes](index.md) · [Generators](category-generators.md)

Generate a seamless triangular lattice of antialiased lines.

![Triangle Grid node](images/triangle_grid.png)

**Type:** `triangle_grid`. **Inputs:** none. **Output:** `out`.

| Parameter | Type | Default | Description |
| --- | --- | --- | --- |
| `columns` | number | `8.0` | Number of cells or row pairs along this axis, rounded to an integer. |
| `rows` | number | `5.0` | Number of cells or row pairs along this axis, rounded to an integer. |
| `line_width` | number | `0.054999999701976776` | Half-width of lattice lines as a fraction of one lattice unit. |

## Example

[Open the editable example graph](../examples/triangle_grid.json) in Patachon.

![Example graph for Triangle Grid](images/triangle_grid-graph.png)

![Rendered output from Triangle Grid](images/triangle_grid-output.png)
