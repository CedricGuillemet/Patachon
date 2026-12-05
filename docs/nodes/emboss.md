# Emboss

[All built-in nodes](index.md) · [Filters](category-filters.md)

Add baked directional lighting and optional gloss to an image using a height map. Uses the color input's luminance as height when no map is connected.

![Emboss node](images/emboss.png)

**Type:** `emboss`. **Inputs:** `in`, `height`. **Output:** `out`.

| Parameter | Type | Default | Description |
| --- | --- | --- | --- |
| `radius` | number | `1.0` | Distance in pixels between the center and its neighboring samples. |
| `depth` | number | `3.0` | Scale the height differences that tilt the surface. |
| `angle` | number | `45.0` | Light direction in degrees in the texture plane. |
| `elevation` | number | `45.0` | Angle of the light above the texture plane, in degrees. |
| `gloss` | number | `0.0` | Strength and spread of the specular highlight. |
| `highlight` | rgb | `[1.0, 1.0, 1.0]` | Tint around directly lit slopes and specular highlights. |
| `shadow` | rgb | `[0.10000000149011612, 0.10000000149011612, 0.10000000149011612]` | Multiplier tint in the shadowed slopes. |

## Example

[Open the editable example graph](../examples/emboss.json) in Patachon.

![Example graph for Emboss](images/emboss-graph.png)

![Rendered output from Emboss](images/emboss-output.png)
