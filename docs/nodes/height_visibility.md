# Height Visibility

[All built-in nodes](index.md) · [Material](category-material.md)

Estimate ambient visibility and a bent normal by integrating the unblocked directions above a height field. AO is white where fully visible. The bent normal points toward the average open direction about the UV plane; it is not a local slope normal.

![Height Visibility node](images/height_visibility.png)

**Type:** `height_visibility`. **Inputs:** `in`. **Outputs:** `ao`, `bent_normal`.

| Parameter | Type | Default | Description |
| --- | --- | --- | --- |
| `distance` | number | `48.0` | Maximum horizontal trace distance. Zero returns unoccluded visibility. |
| `steps` | number | `24.0` | Number of samples per trace; increase for long traces or thin blockers. |
| `directions` | number | `16.0` | Number of uniformly spaced azimuths integrated around each pixel. |
| `spread` | number | `90.0` | Cone half-angle from straight up in degrees. Ninety covers the whole upper hemisphere. |
| `height_scale` | number | `0.20000000298023224` | Physical rise of a unit height across a UV tile. |
| `bias` | number | `0.0020000000949949026` | Minimum height rise considered, to limit self-shadowing. |
| `wrap` | boolean | `false` | Continue tracing across tile boundaries rather than stopping at the image edge. |
| `format` | choice | `"OpenGL"` | DirectX flips the encoded green (Y) component. Does not affect AO. Choices: `OpenGL`, `DirectX`. |

## Example

[Open the editable example graph](../examples/height_visibility.json) in Patachon.

![Example graph for Height Visibility](images/height_visibility-graph.png)

![Rendered output from Height Visibility](images/height_visibility-output.png)

The saved graph displays `ao`. Select `bent_normal` as the material output to see the mean open direction.

![Bent normal output](images/height_visibility-bent-normal.png)
