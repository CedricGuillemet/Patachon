# Trapezoid Transform

[All built-in nodes](index.md) · [Transforms](category-transforms.md)

Project the image onto a centered trapezoid with independent top and bottom width.

![Trapezoid Transform node](images/trapezoid_transform.png)

**Type:** `trapezoid_transform`. **Inputs:** `in`. **Output:** `out`.

| Parameter | Type | Default | Description |
| --- | --- | --- | --- |
| `top` | number | `0.550000011920929` | Width of the edge relative to the output canvas. |
| `bottom` | number | `1.0` | Width of the edge relative to the output canvas. |
| `filter` | choice | `"Bilinear"` | Bilinear smooths resampling; Nearest preserves discrete labels. Choices: `Bilinear`, `Nearest`. |
| `background` | rgba | `[0.0, 0.0, 0.0, 0.0]` | Fill color outside the projected image. |

## Example

[Open the editable example graph](../examples/trapezoid_transform.json) in Patachon.

![Example graph for Trapezoid Transform](images/trapezoid_transform-graph.png)

![Rendered output from Trapezoid Transform](images/trapezoid_transform-output.png)
