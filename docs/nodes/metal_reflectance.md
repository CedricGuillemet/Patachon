# Metal Reflectance

[All built-in nodes](index.md) · [Material](category-material.md)

Return a linear RGB normal-incidence reflectance swatch for a selected metal. Use it for base color at full metalness, or for specular color in a specular/glossiness material.

![Metal Reflectance node](images/metal_reflectance.png)

**Type:** `metal_reflectance`. **Inputs:** none. **Output:** `out`.

The presets decode the [Filament metallic sRGB samples](https://github.com/google/filament/blob/main/docs_src/src_mdbook/src/notes/material_properties.md#metallic-samples) to linear RGB. They are approximate pure-metal starting points, not spectral optical constants. The node does not set metalness or roughness.

| Parameter | Type | Default | Description |
| --- | --- | --- | --- |
| `metal` | choice | `"Gold"` | Choose an approximate pure-metal reflectance swatch based on the Filament metallic samples. Choices: `Gold`, `Silver`, `Aluminum`, `Iron`, `Copper`, `Titanium`, `Platinum`. |

## Example

[Open the editable example graph](../examples/metal_reflectance.json) in Patachon.

![Example graph for Metal Reflectance](images/metal_reflectance-graph.png)

![Rendered output from Metal Reflectance](images/metal_reflectance-output.png)
