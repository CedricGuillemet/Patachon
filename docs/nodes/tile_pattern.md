# Tile Pattern

[All built-in nodes](index.md) · [Generators](category-generators.md)

Stamp shapes or an image into a seamless grid with deterministic random placement, rotation, omissions, and tile splitting.

![Tile Pattern node](images/tile_pattern.png)

**Type:** `tile_pattern`. **Inputs:** `pattern`. **Output:** `out`.

| Parameter | Type | Default | Description |
| --- | --- | --- | --- |
| `pattern` | choice | `"Rectangle"` | Stamp rectangles, disks, or the image connected to Pattern. Choices: `Rectangle`, `Disk`, `Image`. |
| `columns` | number | `8.0` | Number of horizontal or vertical repeats, rounded to an integer. |
| `rows` | number | `8.0` | Number of horizontal or vertical repeats, rounded to an integer. |
| `seed` | number | `0.0` | Integer seed for deterministic variation. |
| `size` | number | `0.800000011920929` | Width and height relative to each tile cell. |
| `jitter` | number | `0.0` | Maximum random shift as a fraction of the tile cell size. |
| `rotation` | number | `0.0` | Maximum random rotation in either direction, in degrees. |
| `skip` | number | `0.0` | Probability of omitting a tile. |
| `split` | number | `0.0` | Probability of bisecting a tile before placing two smaller stamps. |

## Example

[Open the editable example graph](../examples/tile_pattern.json) in Patachon.

![Example graph for Tile Pattern](images/tile_pattern-graph.png)

![Rendered output from Tile Pattern](images/tile_pattern-output.png)
