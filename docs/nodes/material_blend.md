# Material Blend

[All built-in nodes](index.md) · [Material](category-material.md)

Blend two sets of metallic/roughness maps under one mask or height comparison, or switch all the maps together. Normals are mixed and renormalized; unconnected slots use Material Channels defaults.

![Material Blend node](images/material_blend.png)

**Type:** `material_blend`. **Inputs:** `mask`, `a_base_color`, `a_base_metalness`, `a_specular_roughness`, `a_normal`, `a_height`, `a_ao`, `a_geometry_opacity`, `a_emission_color`, `b_base_color`, `b_base_metalness`, `b_specular_roughness`, `b_normal`, `b_height`, `b_ao`, `b_geometry_opacity`, `b_emission_color`. **Outputs:** `base_color`, `base_metalness`, `specular_roughness`, `normal`, `height`, `ao`, `geometry_opacity`, `emission_color`, `mask`.

| Parameter | Type | Default | Description |
| --- | --- | --- | --- |
| `mode` | choice | `"Mask"` | Use the mask (white when unconnected), compare heights, or forward only A or B. Choices: `Mask`, `Height`, `A only`, `B only`. |
| `amount` | number | `1.0` | Maximum contribution from B in Mask and Height modes. The mask output exposes this common weight before per-map alpha. |
| `bias` | number | `0.0` | Add this offset to the B height for the comparison without changing its output value. |
| `width` | number | `0.11999999731779099` | Half-width of the smooth height transition. Zero makes a hard comparison. |

## Example

The example uses the blue material's height to blend it over a brown material; the same decision also blends roughness. Connect the node's `mask` output to the material output to inspect that decision in isolation. Only channels wired to the next node affect that node; a material is not packed into one connection.

[Open the editable example graph](../examples/material_blend.json) in Patachon.

![Example graph for Material Blend](images/material_blend-graph.png)

![Rendered output from Material Blend](images/material_blend-output.png)
