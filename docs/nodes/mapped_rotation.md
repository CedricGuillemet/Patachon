# Mapped Rotation

[All built-in nodes](index.md) · [Transforms](category-transforms.md)

Rotate source UVs per pixel using a signed rotation map and optional RG pivot map. UVs repeat seamlessly or use a background outside the image.

![Mapped Rotation node](images/mapped_rotation.png)

**Type:** `mapped_rotation`. **Inputs:** `in`, `rotation`, `pivot`. **Output:** `out`.

| Parameter | Type | Default | Description |
| --- | --- | --- | --- |
| `turns` | number | `1.0` | Clockwise turns per unit of signed linear luminance in the rotation map, weighted by its alpha. |
| `angle` | number | `0.0` | Additional clockwise rotation, in degrees, applied even when no map is connected. |
| `x` | number | `0.5` | Fallback pivot when no pivot map is connected or its sample is transparent. |
| `y` | number | `0.5` | Fallback pivot when no pivot map is connected or its sample is transparent. |
| `boundary` | choice | `"Repeat"` | Wrap on both axes or use the background when rotated UVs fall outside the image. Choices: `Repeat`, `Background`. |
| `filter` | choice | `"Bilinear"` | Use nearest texels or bilinear sampling, including across repeated edges. Choices: `Bilinear`, `Nearest`. |
| `background` | rgba | `[0.0, 0.0, 0.0, 0.0]` | RGBA outside the source domain when Background is selected. |

## Example

[Open the editable example graph](../examples/mapped_rotation.json) in Patachon.

![Example graph for Mapped Rotation](images/mapped_rotation-graph.png)

![Rendered output from Mapped Rotation](images/mapped_rotation-output.png)
