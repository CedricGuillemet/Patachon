# Height Shadows

[All built-in nodes](index.md) · [Material](category-material.md)

Measure height-field occlusion toward a distant light and output an opaque grayscale visibility mask (white is lit). This estimates shadows within the 2D height map, not visibility on a 3D mesh.

![Height Shadows node](images/height_shadows.png)

**Type:** `height_shadows`. **Inputs:** `in`. **Output:** `out`.

| Parameter | Type | Default | Description |
| --- | --- | --- | --- |
| `azimuth` | number | `35.0` | Direction from the surface toward the light, in degrees. Zero is right; positive turns upward. |
| `elevation` | number | `30.0` | Angle above the surface plane in degrees. |
| `softness` | number | `0.0` | Angular radius of a soft light in degrees. Zero traces a single hard direction. |
| `height_scale` | number | `0.20000000298023224` | Physical rise of a unit height across a UV tile. |
| `distance` | number | `64.0` | Maximum horizontal trace distance. Zero disables shadows. |
| `steps` | number | `64.0` | Number of samples per trace; increase for long traces or thin blockers. |
| `bias` | number | `0.0020000000949949026` | Minimum height rise considered, to limit self-shadowing. |
| `wrap` | boolean | `false` | Continue tracing across tile boundaries rather than stopping at the image edge. |

## Example

[Open the editable example graph](../examples/height_shadows.json) in Patachon.

![Example graph for Height Shadows](images/height_shadows-graph.png)

![Rendered output from Height Shadows](images/height_shadows-output.png)
