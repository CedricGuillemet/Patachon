# Blur

[All built-in nodes](index.md) · [Filters](category-filters.md)

Filter a texture in straight alpha using a box, Gaussian, or directional kernel.

![Blur node](images/blur.png)

**Type:** `blur`. **Inputs:** `in`. **Output:** `out`.

| Parameter | Type | Default | Description |
| --- | --- | --- | --- |
| `blur` | choice | `"Gaussian"` | Choose a box average, Gaussian falloff, or directional average. Choices: `Box`, `Gaussian`, `Directional`. |
| `radius` | number | `6.0` | Maximum sampling distance in texture pixels. |
| `angle` | number | `0.0` | Direction of the directional kernel in degrees. |

## Example

[Open the editable example graph](../examples/blur.json) in Patachon.

![Example graph for Blur](images/blur-graph.png)

![Rendered output from Blur](images/blur-output.png)
