# Axial Gradient

[All built-in nodes](index.md) · [Generators](category-generators.md)

Generate an opaque linear ramp from a black point to a white point in UV space.

![Axial Gradient node](images/axial_gradient.png)

**Type:** `axial_gradient`. **Inputs:** none. **Output:** `out`.

| Parameter | Type | Default | Description |
| --- | --- | --- | --- |
| `start_x` | number | `0.20000000298023224` | UV coordinate of the black endpoint. |
| `start_y` | number | `0.20000000298023224` | UV coordinate of the black endpoint. |
| `end_x` | number | `0.800000011920929` | UV coordinate of the white endpoint. Equal endpoints produce black. |
| `end_y` | number | `0.800000011920929` | UV coordinate of the white endpoint. Equal endpoints produce black. |

## Example

[Open the editable example graph](../examples/axial_gradient.json) in Patachon.

![Example graph for Axial Gradient](images/axial_gradient-graph.png)

![Rendered output from Axial Gradient](images/axial_gradient-output.png)
