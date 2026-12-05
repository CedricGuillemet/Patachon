# Arc Pavement

[All built-in nodes](index.md) · [Generators](category-generators.md)

Lay out repeating arched courses of cobblestones with joints and individually seeded heights. Outputs grayscale height; the brick footprint is built in.

![Arc Pavement node](images/arc_pavement.png)

**Type:** `arc_pavement`. **Inputs:** none. **Output:** `out`.

| Parameter | Type | Default | Description |
| --- | --- | --- | --- |
| `columns` | number | `3.0` | Number of complete arches across the tile. |
| `rows` | number | `9.0` | Number of curved courses stacked vertically per tile. |
| `bricks` | number | `7.0` | Number of individual bricks along each arch. |
| `curvature` | number | `0.550000011920929` | Peak rise relative to one course height. Zero lays straight courses. |
| `gap` | number | `0.09000000357627869` | Width of the dark joints as a fraction of a brick. |
| `variation` | number | `0.3499999940395355` | Strength of the per-brick height variation. |
| `seed` | number | `0.0` | Seed for repeatable, seamless brick heights. |

## Example

[Open the editable example graph](../examples/arc_pavement.json) in Patachon.

![Example graph for Arc Pavement](images/arc_pavement-graph.png)

![Rendered output from Arc Pavement](images/arc_pavement-output.png)
