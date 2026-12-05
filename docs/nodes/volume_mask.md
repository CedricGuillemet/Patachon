# 3D Volume Mask

[All built-in nodes](index.md) · [Generators](category-generators.md)

Mask a rotated 3D primitive in the space described by Position RGB. Without Position, show a planar UV slice through the volume.

![3D Volume Mask node](images/volume_mask.png)

**Type:** `volume_mask`. **Inputs:** `position`. **Output:** `out`.

| Parameter | Type | Default | Description |
| --- | --- | --- | --- |
| `shape` | choice | `"Sphere"` | Sphere, box, or cylinder with its local axis along Z. Choices: `Sphere`, `Box`, `Cylinder`. |
| `center` | vector3 | `[0.5, 0.5, 0.5]` | XYZ center of the mask primitive. |
| `radius_x` | number | `0.36000001430511475` | Half extent along this local axis. |
| `radius_y` | number | `0.36000001430511475` | Half extent along this local axis. |
| `radius_z` | number | `0.36000001430511475` | Half extent along this local axis. |
| `rotation_x` | number | `0.0` | Rotation about this axis in degrees, applied X then Y then Z. |
| `rotation_y` | number | `0.0` | Rotation about this axis in degrees, applied X then Y then Z. |
| `rotation_z` | number | `0.0` | Rotation about this axis in degrees, applied X then Y then Z. |
| `feather` | number | `0.05000000074505806` | Inward fade as a fraction of the primitive's normalized radius. |
| `slice` | number | `0.5` | Z coordinate of the UV slice when Position is not connected. |

## Example

[Open the editable example graph](../examples/volume_mask.json) in Patachon.

![Example graph for 3D Volume Mask](images/volume_mask-graph.png)

![Rendered output from 3D Volume Mask](images/volume_mask-output.png)
