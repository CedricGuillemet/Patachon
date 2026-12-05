# Tile-Safe Transform

[All built-in nodes](index.md) · [Transforms](category-transforms.md)

Repeat, rotate, reflect, and shift an image on the graph's texel grid. Integer repeats, quadrant rotations, and nearest sampling preserve periodic boundaries without interpolation.

![Tile-Safe Transform node](images/tile_safe_transform.png)

**Type:** `tile_safe_transform`. **Inputs:** `in`. **Output:** `out`.

| Parameter | Type | Default | Description |
| --- | --- | --- | --- |
| `tiles` | number | `1.0` | Number of repeats on both axes, rounded to an integer. |
| `x` | number | `0.0` | Move the result right or up in UV units. Tile-Safe Transform rounds the shift to whole graph texels. |
| `y` | number | `0.0` | Move the result right or up in UV units. Tile-Safe Transform rounds the shift to whole graph texels. |
| `angle` | choice | `"0"` | Counterclockwise rotation of the tile in degrees. Choices: `0`, `90`, `180`, `270`. |
| `mirror` | choice | `"None"` | Reverse source coordinates on the selected axes, before display rotation. Choices: `None`, `X`, `Y`, `Both`. |

## Example

[Open the editable example graph](../examples/tile_safe_transform.json) in Patachon.

![Example graph for Tile-Safe Transform](images/tile_safe_transform-graph.png)

![Rendered output from Tile-Safe Transform](images/tile_safe_transform-output.png)
