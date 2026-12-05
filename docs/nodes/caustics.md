# Caustics

[All built-in nodes](index.md) · [Generators](category-generators.md)

Refract light through a height field and accumulate the projected rays on a plane below it. Outputs linear grayscale with HDR headroom. Rays that miss the image are discarded.

![Caustics node](images/caustics.png)

**Type:** `caustics`. **Inputs:** `height`. **Output:** `out`.

The node casts one ray per height texel. Height luminance sets surface elevation; the height texture's alpha weights ray energy. The receiver is flat and there is no spectral dispersion, occlusion between rays, or wrapping at the image borders. Graph values above white are retained, but a PNG clips them. Use Exposure before export to bring highlights into range.

| Parameter | Type | Default | Description |
| --- | --- | --- | --- |
| `height_scale` | number | `0.05999999865889549` | Convert normalized height into the same units as image width. |
| `distance` | number | `0.11999999731779099` | Distance from zero height to the projection plane, in image-width units. |
| `ior` | number | `1.3329999446868896` | Index of refraction from air into the surface. One causes no refraction. |
| `radius` | number | `2.0` | Integer radius of each projected spot; higher values soften the caustics. |
| `gain` | number | `0.44999998807907104` | Energy emitted per source texel. The output may exceed one. |
| `source` | choice | `"Overhead"` | Overhead emits parallel downward rays. Point emits rays from the given position. Choices: `Overhead`, `Point`. |
| `light_x` | number | `0.5` | Position of the point light in image-width units above the projection plane. |
| `light_y` | number | `0.5` | Position of the point light in image-width units above the projection plane. |
| `light_z` | number | `1.5` | Position of the point light in image-width units above the projection plane. |

## Example

[Open the editable example graph](../examples/caustics.json) in Patachon.

![Example graph for Caustics](images/caustics-graph.png)

![Rendered output from Caustics](images/caustics-output.png)
