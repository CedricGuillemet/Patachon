# Blend

[All built-in nodes](index.md) · [Compositing](category-compositing.md)

Composite a top image over a base image with a selectable RGB blend operation.

![Blend node](images/blend.png)

**Type:** `blend`. **Inputs:** `base`, `top`. **Output:** `out`.

| Parameter | Type | Default | Description |
| --- | --- | --- | --- |
| `blend` | choice | `"Normal"` | RGB operation applied where the base and top images overlap. Choices: `Normal`, `Multiply`, `Screen`, `Add`, `Overlay`, `Subtract`, `Min`, `Max`, `Color Burn`, `Color Dodge`, `Difference`, `Linear Burn`, `Color`, `Luminosity`, `Dissolve`. |
| `opacity` | number | `1.0` | Coverage multiplier applied to the top input. |
| `seed` | number | `0.0` | Controls the deterministic per-pixel pattern in Dissolve mode only. |

## Example

The example uses **Color** to keep the base image's luminance and take the top image's chroma. **Luminosity** reverses those roles. **Dissolve** uses opacity and top alpha as the probability of selecting each top texel rather than interpolating between images.

[Open the editable example graph](../examples/blend.json) in Patachon.

![Example graph for Blend](images/blend-graph.png)

![Rendered output from Blend](images/blend-output.png)
