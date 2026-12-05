# Radial Gradient

[All built-in nodes](index.md) · [Generators](category-generators.md)

Generate an opaque grayscale ramp by distance from a center or by angle around it.

![Radial Gradient node](images/radial_gradient.png)

**Type:** `radial_gradient`. **Inputs:** none. **Output:** `out`.

| Parameter | Type | Default | Description |
| --- | --- | --- | --- |
| `mode` | choice | `"Radial"` | Radial varies with distance; Circular sweeps black to white counterclockwise. Choices: `Radial`, `Circular`. |
| `x` | number | `0.5` | Horizontal center in normalized UV coordinates. |
| `y` | number | `0.5` | Vertical center in normalized UV coordinates, measured from the bottom. |
| `radius` | number | `0.5` | Distance from the center to black in UV units (Radial only). |
| `falloff` | number | `1.0` | Ramp exponent; larger values concentrate brightness near the bright end. |
| `angle` | number | `0.0` | Circular seam direction in degrees counterclockwise from positive U. |

## Example

[Open the editable example graph](../examples/radial_gradient.json) in Patachon.

![Example graph for Radial Gradient](images/radial_gradient-graph.png)

![Rendered output from Radial Gradient](images/radial_gradient-output.png)
