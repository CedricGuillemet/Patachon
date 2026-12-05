# Crop Maps

[All built-in nodes](index.md) · [Transforms](category-transforms.md)

Resample a rectangular region into the full output. Use A alone for a single image or crop up to eight aligned maps at once. The selected normal map is reoriented and renormalized. Output size is unchanged.

![Crop Maps node](images/crop_maps.png)

**Type:** `crop_maps`. **Inputs:** `a`, `b`, `c`, `d`, `e`, `f`, `g`, `h`. **Outputs:** `a`, `b`, `c`, `d`, `e`, `f`, `g`, `h`.

| Parameter | Type | Default | Description |
| --- | --- | --- | --- |
| `x` | number | `0.5` | Center of the selected region in source UV coordinates. |
| `y` | number | `0.5` | Center of the selected region in source UV coordinates. |
| `width` | number | `0.5` | Extent of the selected region in source UV units before rotation. |
| `height` | number | `0.5` | Extent of the selected region in source UV units before rotation. |
| `angle` | number | `0.0` | Counterclockwise rotation of the selected region in the source image. |
| `background` | rgba | `[0.0, 0.0, 0.0, 0.0]` | Color used outside the source and for disconnected color maps. The selected normal output instead uses a flat normal with matching alpha. |
| `normal_slot` | choice | `"None"` | Reorient and renormalize this tangent-space normal map; all other maps are sampled as-is. Choices: `None`, `A`, `B`, `C`, `D`, `E`, `F`, `G`, `H`. |
| `format` | choice | `"OpenGL"` | Choose the Y convention of the selected normal input and output. Choices: `OpenGL`, `DirectX`. |

## Example

[Open the editable example graph](../examples/crop_maps.json) in Patachon.

![Example graph for Crop Maps](images/crop_maps-graph.png)

![Rendered output from Crop Maps](images/crop_maps-output.png)
