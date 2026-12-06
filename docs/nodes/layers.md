# Layers

[All built-in nodes](index.md) · [Compositing](category-compositing.md)

Composite ordered inputs back to front using one blend mode and independent layer opacities.

![Layers node](images/layers.png)

**Type:** `layers`. **Inputs:** `layer_1`, `layer_2`, … (one spare input). **Output:** `out`.

| Parameter | Type | Default | Description |
| --- | --- | --- | --- |
| `blend` | choice | `"Normal"` | RGB operation applied where the base and top images overlap. Choices: `Normal`, `Multiply`, `Screen`, `Add`, `Overlay`, `Subtract`, `Min`, `Max`, `Color Burn`, `Color Dodge`, `Difference`, `Linear Burn`, `Color`, `Luminosity`, `Dissolve`. |
| `seed` | number | `0.0` | Controls the deterministic per-pixel pattern in Dissolve mode only. |
| `opacity_N` | number | `1.0` | Coverage multiplier for this input layer. |

## Example

[Open the editable example graph](../examples/layers.json) in Patachon.

![Example graph for Layers](images/layers-graph.png)

![Rendered output from Layers](images/layers-output.png)
