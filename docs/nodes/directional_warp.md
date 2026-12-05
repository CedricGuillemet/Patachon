# Directional Warp

[All built-in nodes](index.md) · [Transforms](category-transforms.md)

Resample along an image-controlled UV displacement. Optional trails follow the displacement field, and texture edges clamp.

![Directional Warp node](images/directional_warp.png)

**Type:** `directional_warp`. **Inputs:** `in`, `intensity_map`, `angle_map`. **Output:** `out`.

| Parameter | Type | Default | Description |
| --- | --- | --- | --- |
| `strength` | number | `0.10000000149011612` | Maximum signed displacement in UV units; a wired intensity map scales it. |
| `angle` | number | `0.0` | Base UV direction in degrees. |
| `angle_span` | number | `360.0` | Additional rotation in degrees at white in a wired angle map. |
| `trail` | number | `0.0` | Additional distance to travel along the local field, relative to the first displacement. |
| `trail_mode` | choice | `"Average"` | Average trail taps or keep the tap with the lowest or highest covered luminance. Choices: `Average`, `Min`, `Max`. |
| `fade` | number | `0.0` | Reduce the contribution of trail samples farther along the path. |

## Example

[Open the editable example graph](../examples/directional_warp.json) in Patachon.

![Example graph for Directional Warp](images/directional_warp-graph.png)

![Rendered output from Directional Warp](images/directional_warp-output.png)
