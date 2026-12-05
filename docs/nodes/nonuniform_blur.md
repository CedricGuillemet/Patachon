# Non-Uniform Blur

[All built-in nodes](index.md) · [Filters](category-filters.md)

Blur the source with a radius driven by a map. Uses alpha-weighted sampling with adjustable directional bias and spread.

![Non-Uniform Blur node](images/nonuniform_blur.png)

**Type:** `nonuniform_blur`. **Inputs:** `in`, `blur_map`. **Output:** `out`.

| Parameter | Type | Default | Description |
| --- | --- | --- | --- |
| `radius` | number | `14.0` | Pixel radius at white in the blur map; black leaves the source unchanged. |
| `angle` | number | `0.0` | Direction of anisotropy and sample bias, in degrees. |
| `anisotropy` | number | `0.0` | Compress the kernel perpendicular to the angle. |
| `bias` | number | `0.0` | Offset the sample kernel in the chosen direction. |
| `samples` | number | `4.0` | Number of radial samples in each blade, rounded to an integer. |
| `blades` | number | `7.0` | Number of angular sampling sectors, rounded to an integer. |

## Example

[Open the editable example graph](../examples/nonuniform_blur.json) in Patachon.

![Example graph for Non-Uniform Blur](images/nonuniform_blur-graph.png)

![Rendered output from Non-Uniform Blur](images/nonuniform_blur-output.png)
