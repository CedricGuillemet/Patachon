# 3D Planar Projection

[All built-in nodes](index.md) · [Transforms](category-transforms.md)

Project a decal along a signed cardinal axis onto a baked XYZ position map. Encoded world-space normals and depth limit coverage; no mesh, baker, or hidden-surface test is used.

![3D Planar Projection node](images/planar_projection.png)

**Type:** `planar_projection`. **Inputs:** `position`, `normal`, `decal`. **Output:** `out`.

| Parameter | Type | Default | Description |
| --- | --- | --- | --- |
| `axis` | choice | `"+Z"` | World direction that faces the projector. Choices: `+X`, `-X`, `+Y`, `-Y`, `+Z`, `-Z`. |
| `origin` | choice | `"XYZ"` | Use the center coordinates or read the projector origin from the position map at the specified UV. Choices: `XYZ`, `Sample position map`. |
| `center` | vector3 | `[0.5, 0.5, 0.5]` | XYZ coordinates in the same units as the baked position map. |
| `u` | number | `0.5` | Position-map coordinate (U right, V up) used in Sample position map mode. |
| `v` | number | `0.5` | Position-map coordinate (U right, V up) used in Sample position map mode. |
| `width` | number | `0.6499999761581421` | Size of the projected rectangle in position-map units. |
| `height` | number | `0.6499999761581421` | Size of the projected rectangle in position-map units. |
| `angle` | number | `0.0` | Counterclockwise texture rotation in degrees. |
| `depth` | number | `0.5` | Maximum distance from the projection plane on either side. |
| `depth_fade` | number | `0.10000000149011612` | Distance before the depth boundary over which alpha fades. |
| `facing` | number | `0.10000000149011612` | Minimum dot product between the world normal and the projector facing direction. |
| `normal_fade` | number | `0.15000000596046448` | Dot-product interval above the minimum over which alpha fades in. |

## Example

[Open the editable example graph](../examples/planar_projection.json) in Patachon.

![Example graph for 3D Planar Projection](images/planar_projection-graph.png)

![Rendered output from 3D Planar Projection](images/planar_projection-output.png)
