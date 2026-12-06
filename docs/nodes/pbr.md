# OpenPBR Surface

[All built-in nodes](index.md) · [Material](category-material.md)

Describe an OpenPBR Surface and output an approximate lit RGBA swatch. The editor preview shades connected maps on a UV-mapped sphere.

![OpenPBR Surface node](images/pbr.png)

**Type:** `pbr`. **Inputs:** `base_color`, `specular_roughness`, `base_metalness`, `geometry_opacity`, `emission_color`. **Output:** `out`.

| Parameter | Type | Default | Description |
| --- | --- | --- | --- |
| `base_weight` | number | `1.0` | Strength of the underlying diffuse or metallic substrate. |
| `base_color` | rgb | `[0.800000011920929, 0.800000011920929, 0.800000011920929]` | Linear reflectance or metallic tint of the substrate. |
| `base_diffuse_roughness` | number | `0.0` | Angular roughness of the diffuse reflection. |
| `base_metalness` | number | `0.0` | Fraction of the base treated as a conductor. |
| `specular_weight` | number | `1.0` | Multiplier on the primary dielectric reflection. |
| `specular_color` | rgb | `[1.0, 1.0, 1.0]` | Tint of the primary dielectric reflection. |
| `specular_roughness` | number | `0.30000001192092896` | Perceptual roughness of the primary highlight. |
| `specular_ior` | number | `1.5` | Index of refraction at the base dielectric interface. |
| `specular_roughness_anisotropy` | number | `0.0` | Directional variation of the primary roughness. |
| `transmission_weight` | number | `0.0` | Fraction of the dielectric base that transmits light. |
| `transmission_color` | rgb | `[1.0, 1.0, 1.0]` | Tint of light transmitted through the material. |
| `transmission_depth` | number | `0.0` | Distance over which transmission color is attained. |
| `transmission_scatter` | rgb | `[0.0, 0.0, 0.0]` | Volume scattering coefficient by channel. |
| `transmission_scatter_anisotropy` | number | `0.0` | Directionality of scattering in transmission. |
| `transmission_dispersion_scale` | number | `0.0` | Strength of wavelength-dependent refraction. |
| `transmission_dispersion_abbe_number` | number | `20.0` | Abbe number controlling the material's optical dispersion. |
| `subsurface_weight` | number | `0.0` | Fraction of diffuse lighting due to subsurface scattering. |
| `subsurface_color` | rgb | `[0.800000011920929, 0.800000011920929, 0.800000011920929]` | Linear scattering reflectance. |
| `subsurface_radius` | number | `1.0` | Mean scattering distance. |
| `subsurface_radius_scale` | rgb | `[1.0, 0.5, 0.25]` | Per-channel multiplier on scattering distance. |
| `subsurface_scatter_anisotropy` | number | `0.0` | Directionality of subsurface scattering. |
| `coat_weight` | number | `0.0` | Coverage of the secondary clear coat. |
| `coat_color` | rgb | `[1.0, 1.0, 1.0]` | Tint of the coating medium. |
| `coat_roughness` | number | `0.0` | Perceptual roughness of the coat highlight. |
| `coat_roughness_anisotropy` | number | `0.0` | Directional variation of coat roughness. |
| `coat_ior` | number | `1.600000023841858` | Index of refraction of the coat dielectric. |
| `coat_darkening` | number | `1.0` | Strength of substrate darkening by the coating. |
| `fuzz_weight` | number | `0.0` | Strength of grazing-angle fiber reflection. |
| `fuzz_color` | rgb | `[1.0, 1.0, 1.0]` | Linear tint of grazing-angle fuzz. |
| `fuzz_roughness` | number | `0.5` | Spread of the grazing-angle fuzz response. |
| `thin_film_weight` | number | `0.0` | Coverage of the iridescent dielectric film. |
| `thin_film_thickness` | number | `0.5` | Optical film thickness in micrometers. |
| `thin_film_ior` | number | `1.399999976158142` | Index of refraction of the film. |
| `emission_luminance` | number | `0.0` | Scale of emitted light. |
| `emission_color` | rgb | `[1.0, 1.0, 1.0]` | Linear color of emitted light. |
| `geometry_opacity` | number | `1.0` | Surface coverage (straight alpha). |
| `geometry_thin_walled` | boolean | `false` | Treat transmission as a thin sheet rather than a solid volume. |
| `geometry_normal` | vector3 | `[0.0, 0.0, 0.0]` | Base shading normal in view space. A zero vector uses the swatch surface normal. |
| `geometry_coat_normal` | vector3 | `[0.0, 0.0, 0.0]` | Coat shading normal in view space. A zero vector uses the swatch surface normal. |
| `geometry_tangent` | vector3 | `[0.0, 0.0, 0.0]` | Direction of base specular anisotropy in view space. A zero vector uses the swatch tangent. |
| `geometry_coat_tangent` | vector3 | `[0.0, 0.0, 0.0]` | Direction of coat anisotropy in view space. A zero vector uses the swatch tangent. |

## Example

[Open the editable example graph](../examples/pbr.json) in Patachon.

![Example graph for OpenPBR Surface](images/pbr-graph.png)

![Rendered output from OpenPBR Surface](images/pbr-output.png)

The capture shows the shaded sphere preview; the graph output remains a flat RGBA swatch. Editor and API sphere presentation settings differ.
