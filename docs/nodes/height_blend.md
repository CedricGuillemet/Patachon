# Height Blend

[All built-in nodes](index.md) · [Material](category-material.md)

Blend competing height maps and expose the visible top weight as a reusable mask.

![Height Blend node](images/height_blend.png)

**Type:** `height_blend`. **Inputs:** `bottom`, `top`, `mask`. **Outputs:** `height`, `mask`.

| Parameter | Type | Default | Description |
| --- | --- | --- | --- |
| `offset` | number | `0.0` | Bias the height comparison toward the top input. |
| `softness` | number | `0.10000000149011612` | Widen the smooth transition between competing heights. |
| `opacity` | number | `1.0` | Limit the contribution of the winning top input. |

## Example

[Open the editable example graph](../examples/height_blend.json) in Patachon.

![Example graph for Height Blend](images/height_blend-graph.png)

![Rendered output from Height Blend](images/height_blend-output.png)
