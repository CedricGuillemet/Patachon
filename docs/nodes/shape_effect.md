# Shape Effect

[All built-in nodes](index.md) · [Filters](category-filters.md)

Render a colored stroke, soft glow, or offset shadow from luminance or alpha, and composite it with the source in straight RGBA.

![Shape Effect node](images/shape_effect.png)

**Type:** `shape_effect`. **Inputs:** `in`. **Output:** `out`.

| Parameter | Type | Default | Description |
| --- | --- | --- | --- |
| `mode` | choice | `"Stroke"` | Choose a hard outline, softly fading glow, or translated glow behind the shape. Choices: `Stroke`, `Glow`, `Drop Shadow`. |
| `source` | choice | `"Luminance"` | Use covered luminance as a mask to fill, or retain the input colors and use their alpha as the mask. Choices: `Luminance`, `Alpha`. |
| `threshold` | number | `0.5` | Minimum mask value treated as inside the shape. |
| `radius` | number | `10.0` | Stroke thickness or glow reach in pixels. |
| `inner` | boolean | `false` | Place Stroke or Glow on the interior edge. Drop Shadow is always behind the source. |
| `spread` | number | `0.11999999731779099` | Fraction of Glow or Drop Shadow radius that stays at full opacity. |
| `offset_x` | number | `8.0` | Drop Shadow offset on this axis in pixels; positive moves right or up. |
| `offset_y` | number | `-8.0` | Drop Shadow offset on this axis in pixels; positive moves right or up. |
| `opacity` | number | `0.800000011920929` | Opacity of the stroke, glow, or shadow. |
| `effect_color` | rgb | `[0.0, 0.0, 0.0]` | Tint for the effect. |
| `fill_color` | rgb | `[1.0, 1.0, 1.0]` | Interior color when the input is interpreted as a luminance mask. |

## Example

[Open the editable example graph](../examples/shape_effect.json) in Patachon.

![Example graph for Shape Effect](images/shape_effect-graph.png)

![Rendered output from Shape Effect](images/shape_effect-output.png)
