# Gradient Map

[All built-in nodes](index.md) · [Filters](category-filters.md)

Use linear luminance to sample a horizontal ramp image or interpolate three editable color stops.

![Gradient Map node](images/gradient_map.png)

**Type:** `gradient_map`. **Inputs:** `in`, `ramp`. **Output:** `out`.

| Parameter | Type | Default | Description |
| --- | --- | --- | --- |
| `low` | rgb | `[0.03999999910593033, 0.05999999865889549, 0.14000000059604645]` | Color at this stop when no ramp image is connected. |
| `middle` | rgb | `[0.2800000011920929, 0.3799999952316284, 0.6800000071525574]` | Color at this stop when no ramp image is connected. |
| `high` | rgb | `[1.0, 0.8600000143051147, 0.6200000047683716]` | Color at this stop when no ramp image is connected. |
| `midpoint` | number | `0.5` | Source luminance corresponding to the middle color stop. |
| `space` | choice | `"Linear RGB"` | Interpolate editable colors in linear RGB or perceptual OKLab. Choices: `Linear RGB`, `OKLab`. |

## Example

[Open the editable example graph](../examples/gradient_map.json) in Patachon.

![Example graph for Gradient Map](images/gradient_map-graph.png)

![Rendered output from Gradient Map](images/gradient_map-output.png)
