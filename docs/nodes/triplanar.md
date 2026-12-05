# Triplanar Projection

[All built-in nodes](index.md) · [Transforms](category-transforms.md)

Project repeating textures from XYZ positions. Blend axis projections with RGB world normals encoded in [0,1]; Y and Z fall back to X. Position and normal alpha mark valid baked pixels.

![Triplanar Projection node](images/triplanar.png)

**Type:** `triplanar`. **Inputs:** `position`, `normal`, `x`, `y`, `z`. **Output:** `out`.

| Parameter | Type | Default | Description |
| --- | --- | --- | --- |
| `axis` | choice | `"All"` | Use normal-weighted projections or force one axis. Choices: `All`, `X`, `Y`, `Z`. |
| `tiling` | number | `3.0` | Repeat count per position-map unit. |
| `sharpness` | number | `4.0` | Raise normal weights to this power before normalizing them. Higher values narrow transitions. |
| `angle` | number | `0.0` | Counterclockwise texture rotation in degrees. |
| `mirrored` | choice | `"Flip U"` | Flip projected U on negative-facing sides or retain the same orientation on both sides. Choices: `Flip U`, `Keep orientation`. |

## Example

[Open the editable example graph](../examples/triplanar.json) in Patachon.

![Example graph for Triplanar Projection](images/triplanar-graph.png)

![Rendered output from Triplanar Projection](images/triplanar-output.png)
