# Bevel

[All built-in nodes](index.md) · [Material](category-material.md)

Convert a thresholded mask into a beveled height map and a matching tangent-space normal map. A connected curve remaps the bevel profile.

![Bevel node](images/bevel.png)

**Type:** `bevel`. **Inputs:** `in`, `curve`. **Outputs:** `height`, `normal`.

| Parameter | Type | Default | Description |
| --- | --- | --- | --- |
| `threshold` | number | `0.5` | Minimum alpha-weighted luminance classified as inside the mask. |
| `width` | number | `12.0` | Extent in pixels. Positive widths slope inward; negative widths slope outward. |
| `profile` | choice | `"Smooth"` | Use a linear ramp or ease both ends. A connected curve takes precedence, sampled left to right at its vertical midpoint. Choices: `Linear`, `Smooth`. |
| `strength` | number | `3.0` | Scale the tilt of the normal map without changing the height map. |
| `format` | choice | `"OpenGL"` | DirectX inverts the normal output's green channel. Choices: `OpenGL`, `DirectX`. |

## Example

[Open the editable example graph](../examples/bevel.json) in Patachon.

![Example graph for Bevel](images/bevel-graph.png)

![Rendered output from Bevel](images/bevel-output.png)
