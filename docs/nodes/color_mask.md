# Color to Mask

[All built-in nodes](index.md) · [Filters](category-filters.md)

Extract a grayscale selection around a reference swatch or reference texture. Input alpha modulates the mask.

![Color to Mask node](images/color_mask.png)

**Type:** `color_mask`. **Inputs:** `in`, `reference`. **Output:** `out`.

| Parameter | Type | Default | Description |
| --- | --- | --- | --- |
| `color` | rgb | `[1.0, 0.0, 0.0]` | Reference swatch used when the reference input is disconnected. |
| `distance` | choice | `"Linear RGB"` | Compare normalized RGB distance, Rec. 709 luminance, OKLab distance, or the angle between encoded normals. Choices: `Linear RGB`, `Luminance`, `OKLab`, `Normal angle`. |
| `threshold` | number | `0.11999999731779099` | Maximum distance for full selection. |
| `fade` | number | `0.05000000074505806` | Additional distance over which the selection fades to zero. |

## Example

[Open the editable example graph](../examples/color_mask.json) in Patachon.

![Example graph for Color to Mask](images/color_mask-graph.png)

![Rendered output from Color to Mask](images/color_mask-output.png)
