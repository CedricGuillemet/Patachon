# Hexagonal Cells

[All built-in nodes](index.md) · [Generators](category-generators.md)

Tile a staggered honeycomb lattice with spherical domes or sharp hexagonal cells. Outputs grayscale mask or height.

![Hexagonal Cells node](images/hex_cells.png)

**Type:** `hex_cells`. **Inputs:** none. **Output:** `out`.

| Parameter | Type | Default | Description |
| --- | --- | --- | --- |
| `profile` | choice | `"Domes"` | Round domes or contiguous hexagon footprints with sharp edges. Choices: `Domes`, `Hexagons`. |
| `columns` | number | `8.0` | Number of centers in one horizontal row. |
| `row_pairs` | number | `5.0` | Number of alternating row pairs in a tile. |
| `gap` | number | `0.07999999821186066` | Fraction of spacing left empty around each cell. |
| `relief` | number | `0.800000011920929` | Blend flat cell tops into a dome or a hexagonal slope. |

## Example

[Open the editable example graph](../examples/hex_cells.json) in Patachon.

![Example graph for Hexagonal Cells](images/hex_cells-graph.png)

![Rendered output from Hexagonal Cells](images/hex_cells-output.png)
