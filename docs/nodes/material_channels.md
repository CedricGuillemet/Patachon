# Material Channels

[All built-in nodes](index.md) · [Material](category-material.md)

Expose independent metallic/roughness material maps with uniform defaults. Each connected input overrides its corresponding output; the normal fallback is flat OpenGL tangent space.

![Material Channels node](images/material_channels.png)

**Type:** `material_channels`. **Inputs:** `base_color`, `base_metalness`, `specular_roughness`, `normal`, `height`, `ao`, `geometry_opacity`, `emission_color`. **Outputs:** `base_color`, `base_metalness`, `specular_roughness`, `normal`, `height`, `ao`, `geometry_opacity`, `emission_color`.

| Parameter | Type | Default | Description |
| --- | --- | --- | --- |
| `base_color` | rgba | `[0.5, 0.5, 0.5, 1.0]` | Linear RGB fallback used when the corresponding map is unconnected. |
| `base_metalness` | number | `0.0` | Grayscale fallback used when the corresponding map is unconnected. |
| `specular_roughness` | number | `0.5` | Grayscale fallback used when the corresponding map is unconnected. |
| `height` | number | `0.5` | Grayscale fallback used when the corresponding map is unconnected. |
| `ao` | number | `1.0` | Grayscale fallback used when the corresponding map is unconnected. |
| `geometry_opacity` | number | `1.0` | Grayscale fallback used when the corresponding map is unconnected. |
| `emission_color` | rgb | `[0.0, 0.0, 0.0]` | Linear RGB fallback used when the corresponding map is unconnected. |

## Example

Wire `base_color`, `base_metalness`, `specular_roughness`, `geometry_opacity`, and `emission_color` to the same-named ports on [OpenPBR Surface](pbr.md). `normal`, `height`, and `ao` are separate maps for downstream processing or export. Keep normal, roughness, and other data maps linear when importing them.

[Open the editable example graph](../examples/material_channels.json) in Patachon.

![Example graph for Material Channels](images/material_channels-graph.png)

![Rendered output from Material Channels](images/material_channels-output.png)
