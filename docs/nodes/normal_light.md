# World Normal Light

[All built-in nodes](index.md) · [Material](category-material.md)

Make a directional light mask from RGB world normals encoded in [0,1]. This is a dot-product mask, not a renderer; it does not cast shadows.

![World Normal Light node](images/normal_light.png)

**Type:** `normal_light`. **Inputs:** `normal`. **Output:** `out`.

| Parameter | Type | Default | Description |
| --- | --- | --- | --- |
| `azimuth` | number | `35.0` | Direction in the XZ plane; zero faces +Z, 90 degrees faces +X. |
| `elevation` | number | `45.0` | Angle above the XZ plane; 90 degrees faces +Y. |
| `focus` | number | `2.0` | Exponent for the positive light/normal dot product. |
| `level` | number | `1.0` | Maximum brightness of the light mask. |

## Example

[Open the editable example graph](../examples/normal_light.json) in Patachon.

![Example graph for World Normal Light](images/normal_light-graph.png)

![Rendered output from World Normal Light](images/normal_light-output.png)
