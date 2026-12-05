# Polar Transform

[All built-in nodes](index.md) · [Transforms](category-transforms.md)

Map the central disk to angle (U) and radius (V), or wrap polar coordinates back into a disk.

![Polar Transform node](images/polar_transform.png)

**Type:** `polar_transform`. **Inputs:** `in`. **Output:** `out`.

| Parameter | Type | Default | Description |
| --- | --- | --- | --- |
| `mode` | choice | `"Cartesian to polar"` | Angle increases counterclockwise; normalized radius 1 touches the edge of the output disk. Choices: `Cartesian to polar`, `Polar to Cartesian`. |
| `angle` | number | `0.0` | Counterclockwise direction for the angle seam, measured from the positive X axis. |

## Example

[Open the editable example graph](../examples/polar_transform.json) in Patachon.

![Example graph for Polar Transform](images/polar_transform-graph.png)

![Rendered output from Polar Transform](images/polar_transform-output.png)
