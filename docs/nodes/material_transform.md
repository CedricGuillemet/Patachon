# Material Transform

[All built-in nodes](index.md) · [Material](category-material.md)

Apply one UV transform to every material map, including adjusting the tangent-space normal for rotation and scale. Unconnected channels use Material Channels defaults.

![Material Transform node](images/material_transform.png)

**Type:** `material_transform`. **Inputs:** `base_color`, `base_metalness`, `specular_roughness`, `normal`, `height`, `ao`, `geometry_opacity`, `emission_color`. **Outputs:** `base_color`, `base_metalness`, `specular_roughness`, `normal`, `height`, `ao`, `geometry_opacity`, `emission_color`.

| Parameter | Type | Default | Description |
| --- | --- | --- | --- |
| `x` | number | `0.0` | Horizontal translation in UV units, positive to the right. |
| `y` | number | `0.0` | Vertical translation in UV units, positive upward. |
| `angle` | number | `0.0` | Counterclockwise rotation in degrees. |
| `scale_x` | number | `1.0` | Width multiplier before rotation. |
| `scale_y` | number | `1.0` | Height multiplier before rotation. |
| `format` | choice | `"OpenGL"` | Tangent-space normal Y convention. Does not affect the other material maps. Choices: `OpenGL`, `DirectX`. |
| `boundary` | choice | `"Transparent"` | Fill with transparent black outside or repeat every map on both axes. Choices: `Transparent`, `Repeat`. |

## Example

[Open the editable example graph](../examples/material_transform.json) in Patachon.

![Example graph for Material Transform](images/material_transform-graph.png)

![Rendered output from Material Transform](images/material_transform-output.png)
