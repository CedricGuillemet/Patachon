# Anisotropic Blur

[All built-in nodes](index.md) · [Filters](category-filters.md)

Apply a configurable directional blur with a smooth transition from a round kernel to a line.

![Anisotropic Blur node](images/anisotropic_blur.png)

**Type:** `anisotropic_blur`. **Inputs:** `in`. **Output:** `out`.

| Parameter | Type | Default | Description |
| --- | --- | --- | --- |
| `radius` | number | `14.0` | Maximum sampling distance in pixels. |
| `angle` | number | `0.0` | Major-axis angle in degrees. |
| `anisotropy` | number | `0.800000011920929` | Zero gives a circular blur; one collapses the kernel to a line. |
| `quality` | choice | `"Fine"` | Fine uses more angular sectors and radial taps. Choices: `Fast`, `Fine`. |

## Example

[Open the editable example graph](../examples/anisotropic_blur.json) in Patachon.

![Example graph for Anisotropic Blur](images/anisotropic_blur-graph.png)

![Rendered output from Anisotropic Blur](images/anisotropic_blur-output.png)
