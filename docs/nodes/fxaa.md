# FXAA

[All built-in nodes](index.md) · [Filters](category-filters.md)

Smooth stair-stepped edges using a contrast-sensitive directional filter. Processes linear color and alpha together to avoid fringes from transparent pixels.

![FXAA node](images/fxaa.png)

**Type:** `fxaa`. **Inputs:** `in`. **Output:** `out`.

| Parameter | Type | Default | Description |
| --- | --- | --- | --- |
| `amount` | number | `1.0` | Mix between the original and the smoothed edge; zero keeps the input exactly. |
| `threshold` | number | `0.07999999821186066` | Minimum neighborhood contrast in premultiplied luminance or alpha required to smooth an edge. |

## Example

[Open the editable example graph](../examples/fxaa.json) in Patachon.

![Example graph for FXAA](images/fxaa-graph.png)

![Rendered output from FXAA](images/fxaa-output.png)
