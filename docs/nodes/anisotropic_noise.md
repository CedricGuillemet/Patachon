# Anisotropic Noise

[All built-in nodes](index.md) · [Generators](category-generators.md)

Generate a seamless grayscale grid of seeded strips. Unequal row and column counts stretch the strips along one axis.

![Anisotropic Noise node](images/anisotropic_noise.png)

**Type:** `anisotropic_noise`. **Inputs:** none. **Output:** `out`.

| Parameter | Type | Default | Description |
| --- | --- | --- | --- |
| `columns` | number | `24.0` | Integer strip grid size along the corresponding axis before rotation. |
| `rows` | number | `4.0` | Integer strip grid size along the corresponding axis before rotation. |
| `seed` | number | `0.0` | Integer seed for the repeating grid. |
| `orientation` | choice | `"Default"` | Rotate the generated strip tile counterclockwise in 90-degree increments. Choices: `Default`, `Rotate 90 degrees`. |
| `smoothness` | number | `0.75` | Fraction of each strip spent fading between neighboring values. Zero yields hard boundaries. |
| `curve` | choice | `"Smooth"` | Use a linear fade or a cubic smoothstep with flat endpoints. Choices: `Linear`, `Smooth`. |
| `offset_x` | number | `0.0` | Shift the sampling position in UV units. An offset of one repeats the same tile. |
| `offset_y` | number | `0.0` | Shift the sampling position in UV units. An offset of one repeats the same tile. |

## Example

[Open the editable example graph](../examples/anisotropic_noise.json) in Patachon.

![Example graph for Anisotropic Noise](images/anisotropic_noise-graph.png)

![Rendered output from Anisotropic Noise](images/anisotropic_noise-output.png)
