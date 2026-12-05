# Color Match

[All built-in nodes](index.md) · [Filters](category-filters.md)

Shift image colors by the OKLab difference between source and target references. An optional mask limits the adjustment; the mask output reports its coverage.

![Color Match node](images/color_match.png)

**Type:** `color_match`. **Inputs:** `in`, `source_color`, `target_color`, `mask`. **Outputs:** `out`, `mask`.

| Parameter | Type | Default | Description |
| --- | --- | --- | --- |
| `source_mode` | choice | `"Average"` | Use the coverage-weighted input average, the swatch, or a per-pixel reference texture. Choices: `Average`, `Swatch`, `Texture`. |
| `target_mode` | choice | `"Swatch"` | Use the swatch or a per-pixel target texture. Choices: `Swatch`, `Texture`. |
| `source` | rgb | `[1.0, 0.0, 0.0]` | Linear RGB reference swatch, also used if its texture is unconnected. |
| `target` | rgb | `[0.11999999731779099, 0.550000011920929, 0.7599999904632568]` | Linear RGB reference swatch, also used if its texture is unconnected. |
| `strength` | number | `1.0` | Amount of the OKLab offset to apply, multiplied by the optional mask. |

## Example

[Open the editable example graph](../examples/color_match.json) in Patachon.

![Example graph for Color Match](images/color_match-graph.png)

![Rendered output from Color Match](images/color_match-output.png)
