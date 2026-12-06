# Transform

[All built-in nodes](index.md) · [Transforms](category-transforms.md)

Translate, rotate, and scale an input about its UV center. Areas outside the input become transparent.

![Transform node](images/transform.png)

**Type:** `transform`. **Inputs:** `in`. **Output:** `out`.

| Parameter | Type | Default | Description |
| --- | --- | --- | --- |
| `x` | number | `0.0` | Horizontal translation in UV units, positive to the right. |
| `y` | number | `0.0` | Vertical translation in UV units, positive upward. |
| `angle` | number | `0.0` | Counterclockwise rotation in degrees. |
| `scale_x` | number | `1.0` | Width multiplier before rotation. |
| `scale_y` | number | `1.0` | Height multiplier before rotation. |

## Example

[Open the editable example graph](../examples/transform.json) in Patachon.

![Example graph for Transform](images/transform-graph.png)

![Rendered output from Transform](images/transform-output.png)
