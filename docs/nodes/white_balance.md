# White Balance

[All built-in nodes](index.md) · [Filters](category-filters.md)

Apply Bradford chromatic adaptation between two blackbody white points, with optional green or magenta tint. Preserves alpha; linear mode retains HDR headroom.

![White Balance node](images/white_balance.png)

**Type:** `white_balance`. **Inputs:** `in`. **Output:** `out`.

| Parameter | Type | Default | Description |
| --- | --- | --- | --- |
| `source` | number | `6504.0` | Blackbody white point in kelvin. Equal temperatures leave chromaticity unchanged. |
| `target` | number | `6504.0` | Blackbody white point in kelvin. Equal temperatures leave chromaticity unchanged. |
| `tint` | number | `0.0` | Apply green gain in stops; negative values produce a magenta cast. |
| `space` | choice | `"Linear"` | Process linear RGB directly or decode, clamp to the display gamut, and re-encode sRGB. Choices: `Linear`, `sRGB`. |

## Example

[Open the editable example graph](../examples/white_balance.json) in Patachon.

![Example graph for White Balance](images/white_balance-graph.png)

![Rendered output from White Balance](images/white_balance-output.png)
