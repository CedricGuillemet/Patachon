# Linear Gradient

[All built-in nodes](index.md) · [Generators](category-generators.md)

Generate an opaque grayscale ramp along a line.

![Linear Gradient node](images/linear_gradient.png)

**Type:** `linear_gradient`. **Inputs:** none. **Output:** `out`.

| Parameter | Type | Default | Description |
| --- | --- | --- | --- |
| `angle` | number | `0.0` | Direction toward white, in degrees counterclockwise from positive U. |
| `width` | number | `1.0` | Distance in UV units from black to white. |
| `offset` | number | `0.0` | Displace the ramp midpoint along its direction, in UV units. |

## Example

[Open the editable example graph](../examples/linear_gradient.json) in Patachon.

![Example graph for Linear Gradient](images/linear_gradient-graph.png)

![Rendered output from Linear Gradient](images/linear_gradient-output.png)
