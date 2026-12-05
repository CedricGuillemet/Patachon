# Blend

[All built-in nodes](index.md) · [Compositing](category-compositing.md)

Composite a top image over a base image with a selectable RGB blend operation.

![Blend node](images/blend.png)

**Type:** `blend`. **Inputs:** `base`, `top`. **Output:** `out`.

| Parameter | Type | Default | Description |
| --- | --- | --- | --- |
| `blend` | choice | `"Normal"` | RGB operation applied where the base and top images overlap. Choices: `Normal`, `Multiply`, `Screen`, `Add`, `Overlay`, `Subtract`, `Min`, `Max`, `Color Burn`, `Color Dodge`, `Difference`, `Linear Burn`. |
| `opacity` | number | `1.0` | Coverage multiplier applied to the top input. |

## Example

[Open the editable example graph](../examples/blend.json) in Patachon.

![Example graph for Blend](images/blend-graph.png)

![Rendered output from Blend](images/blend-output.png)
