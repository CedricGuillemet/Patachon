# Quad Transform

[All built-in nodes](index.md) · [Transforms](category-transforms.md)

Project the image onto four editable convex corners. Degenerate, concave, or crossed corners show the background.

![Quad Transform node](images/quad_transform.png)

**Type:** `quad_transform`. **Inputs:** `in`. **Output:** `out`.

| Parameter | Type | Default | Description |
| --- | --- | --- | --- |
| `bl_x` | number | `0.0` | Horizontal corner position, increasing to the right. |
| `bl_y` | number | `0.0` | Vertical corner position, increasing up. |
| `br_x` | number | `1.0` | Horizontal corner position, increasing to the right. |
| `br_y` | number | `0.0` | Vertical corner position, increasing up. |
| `tr_x` | number | `1.0` | Horizontal corner position, increasing to the right. |
| `tr_y` | number | `1.0` | Vertical corner position, increasing up. |
| `tl_x` | number | `0.0` | Horizontal corner position, increasing to the right. |
| `tl_y` | number | `1.0` | Vertical corner position, increasing up. |
| `filter` | choice | `"Bilinear"` | Bilinear smooths resampling; Nearest preserves discrete labels. Choices: `Bilinear`, `Nearest`. |
| `background` | rgba | `[0.0, 0.0, 0.0, 0.0]` | Fill color outside the projected image. |

## Example

[Open the editable example graph](../examples/quad_transform.json) in Patachon.

![Example graph for Quad Transform](images/quad_transform-graph.png)

![Rendered output from Quad Transform](images/quad_transform-output.png)
