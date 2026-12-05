# Directional Noise

[All built-in nodes](index.md) · [Generators](category-generators.md)

Generate seamless directional grayscale noise by layering oriented streaks on a seeded grid. Profiles are original Patachon variations.

![Directional Noise node](images/directional_noise.png)

**Type:** `directional_noise`. **Inputs:** none. **Output:** `out`.

| Parameter | Type | Default | Description |
| --- | --- | --- | --- |
| `profile` | choice | `"Soft"` | Select soft strokes, a sharper ridge, paired fine fibers, or strokes broken by longitudinal modulation. Choices: `Soft`, `Ridges`, `Fibers`, `Broken`. |
| `scale` | number | `15.0` | Number of cells along each tile axis, rounded to an integer. |
| `seed` | number | `0.0` | Integer seed for the repeating grid. |
| `angle` | number | `25.0` | Long axis of the strokes, counterclockwise from U in degrees. |
| `spread` | number | `7.0` | Maximum independent angle deviation for each stroke, in degrees. |
| `jitter` | number | `0.699999988079071` | Displace stroke centers independently within their cells. |
| `length` | number | `0.8999999761581421` | Half-extent of the stroke along or across its long axis, in cell units. |
| `width` | number | `0.20000000298023224` | Half-extent of the stroke along or across its long axis, in cell units. |
| `offset_x` | number | `0.0` | Shift the sampling position in UV units. An offset of one repeats the same tile. |
| `offset_y` | number | `0.0` | Shift the sampling position in UV units. An offset of one repeats the same tile. |

## Example

[Open the editable example graph](../examples/directional_noise.json) in Patachon.

![Example graph for Directional Noise](images/directional_noise-graph.png)

![Rendered output from Directional Noise](images/directional_noise-output.png)
