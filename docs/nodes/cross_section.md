# Cross Section

[All built-in nodes](index.md) · [Filters](category-filters.md)

Plot a horizontal or vertical heightmap slice as a line or filled profile.

![Cross Section node](images/cross_section.png)

**Type:** `cross_section`. **Inputs:** `in`. **Output:** `out`.

| Parameter | Type | Default | Description |
| --- | --- | --- | --- |
| `axis` | choice | `"Horizontal"` | Horizontal varies source X. Vertical varies source Y. Choices: `Horizontal`, `Vertical`. |
| `position` | number | `0.5` | Fixed coordinate perpendicular to the slice. |
| `scale` | number | `1.0` | Multiplier applied to the source height. |
| `offset` | number | `0.0` | Added to the height after scaling. |
| `style` | choice | `"Solid"` | Draw a solid profile, line, vertical gradient, or gradient reflected around the middle. Choices: `Solid`, `Line`, `Gradient`, `Mirrored gradient`. |
| `thickness` | number | `2.0` | Line width in output texels. |
| `segments` | number | `0.0` | Interpolate between this many evenly spaced linear segments, or use the full profile at zero. |

## Example

[Open the editable example graph](../examples/cross_section.json) in Patachon.

![Example graph for Cross Section](images/cross_section-graph.png)

![Rendered output from Cross Section](images/cross_section-output.png)
