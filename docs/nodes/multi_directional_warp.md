# Multi Directional Warp

[All built-in nodes](index.md) · [Transforms](category-transforms.md)

Sample the input in opposite directions along one or more axes. The intensity map controls the displacement.

![Multi Directional Warp node](images/multi_directional_warp.png)

**Type:** `multi_directional_warp`. **Inputs:** `in`, `intensity_map`. **Output:** `out`.

| Parameter | Type | Default | Description |
| --- | --- | --- | --- |
| `strength` | number | `0.05999999865889549` | Maximum displacement measured in UV units. |
| `angle` | number | `0.0` | Orientation of the first axis, in degrees. |
| `axes` | choice | `"Two"` | Number of equally spaced axes spanning a half-turn. Choices: `One`, `Two`, `Four`. |
| `mode` | choice | `"Average"` | Average all taps or keep the tap with the lowest or highest covered luminance. Choices: `Average`, `Min`, `Max`. |

## Example

[Open the editable example graph](../examples/multi_directional_warp.json) in Patachon.

![Example graph for Multi Directional Warp](images/multi_directional_warp-graph.png)

![Rendered output from Multi Directional Warp](images/multi_directional_warp-output.png)
