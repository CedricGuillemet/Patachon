# 3D Linear Gradient

[All built-in nodes](index.md) · [Generators](category-generators.md)

Project XYZ onto a segment between two points. The RGB channels of Position are XYZ; without it, the node evaluates a planar UV slice.

![3D Linear Gradient node](images/volume_gradient.png)

**Type:** `volume_gradient`. **Inputs:** `position`. **Output:** `out`.

| Parameter | Type | Default | Description |
| --- | --- | --- | --- |
| `start` | vector3 | `[0.0, 0.0, 0.0]` | XYZ endpoint of the black-to-white gradient. |
| `end` | vector3 | `[1.0, 1.0, 1.0]` | XYZ endpoint of the black-to-white gradient. |
| `contrast` | number | `0.0` | Narrow the transition around its halfway point. |
| `slice` | number | `0.5` | Z coordinate of the UV slice when Position is not connected. |

## Example

[Open the editable example graph](../examples/volume_gradient.json) in Patachon.

![Example graph for 3D Linear Gradient](images/volume_gradient-graph.png)

![Rendered output from 3D Linear Gradient](images/volume_gradient-output.png)
