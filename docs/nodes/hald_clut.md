# Hald CLUT

[All built-in nodes](index.md) · [Filters](category-filters.md)

Grade RGB using a lossless Hald PNG without resizing the lookup table. Supports square level 2 to 16 Hald images (8 to 4096 pixels per side) and preserves the input image's alpha.

![Hald CLUT node](images/hald_clut.png)

**Type:** `hald_clut`. **Inputs:** `in`. **Output:** `out`.

| Parameter | Type | Default | Description |
| --- | --- | --- | --- |
| `path` | text | `""` | Hald PNG path relative to the saved graph, or an absolute path. Empty keeps the input unchanged. |
| `color_space` | choice | `"Linear"` | Match the LUT's RGB encoding. sRGB encodes the lookup coordinates and decodes the interpolated result; alpha remains linear. Choices: `Linear`, `sRGB`. |
| `amount` | number | `1.0` | Mix between the input and graded linear RGB. |
| `alpha_weight` | boolean | `false` | Multiply the intensity by the interpolated alpha from the LUT. |

## Example

[Open the editable example graph](../examples/hald_clut.json) in Patachon.

Keep the [example LUT](../examples/assets/hald-cinema.png) at `assets/hald-cinema.png` relative to the graph. The node reads 8- and 16-bit PNG lookup tables and interpolates between eight lattice entries with red varying fastest. Lookup coordinates clamp to 0–1. A missing or malformed table blocks evaluation; an empty path bypasses grading.

![Example graph for Hald CLUT](images/hald_clut-graph.png)

![Rendered output from Hald CLUT](images/hald_clut-output.png)
