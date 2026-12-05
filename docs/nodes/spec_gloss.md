# Specular / Glossiness

[All built-in nodes](index.md) · [Material](category-material.md)

Convert linear metalness/roughness textures to diffuse, specular and glossiness outputs. The packed spec_gloss port stores specular in RGB and glossiness in alpha, not opacity.

![Specular / Glossiness node](images/spec_gloss.png)

**Type:** `spec_gloss`. **Inputs:** `base_color`, `metalness`, `roughness`, `dielectric_f0`. **Outputs:** `diffuse`, `specular`, `glossiness`, `spec_gloss`.

The diffuse output scales base color by the non-metallic fraction. The specular output interpolates from dielectric reflectance to base color as metalness increases. Glossiness is the inverse of perceptual roughness. These are generic linear maps, not renderer-specific BRDF conversions. If exporting a packed [glTF specular/glossiness texture](https://github.com/KhronosGroup/glTF/tree/main/extensions/2.0/Archived/KHR_materials_pbrSpecularGlossiness), apply the sRGB transfer to specular RGB only; preserve glossiness as linear alpha.

| Parameter | Type | Default | Description |
| --- | --- | --- | --- |
| `base_color` | rgba | `[0.5, 0.5, 0.5, 1.0]` | Uniform fallback when the corresponding input map is disconnected. |
| `metalness` | number | `0.0` | Uniform fallback when the corresponding input map is disconnected. |
| `roughness` | number | `0.5` | Uniform fallback when the corresponding input map is disconnected. |
| `dielectric_f0` | number | `0.03999999910593033` | Uniform fallback when the corresponding input map is disconnected. |

## Example

[Open the editable example graph](../examples/spec_gloss.json) in Patachon.

![Example graph for Specular / Glossiness](images/spec_gloss-graph.png)

![Rendered output from Specular / Glossiness](images/spec_gloss-output.png)
