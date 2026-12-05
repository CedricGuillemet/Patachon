# Axial Gradient

[All built-in nodes](index.md) · [Generators](category-generators.md)

Generate linear, triangular or rounded ramps between two points in UV space. Repeat the ramp and move the peak within each repeat.

![Axial Gradient node](images/axial_gradient.png)

**Type:** `axial_gradient`. **Inputs:** none. **Output:** `out`.

| Parameter | Type | Default | Description |
| --- | --- | --- | --- |
| `profile` | choice | `"Linear"` | Linear ends at white. Reflected has straight slopes to and from the peak; Rounded uses a curved profile. Choices: `Linear`, `Reflected`, `Rounded`. |
| `start_x` | number | `0.20000000298023224` | UV coordinate of the black endpoint. |
| `start_y` | number | `0.20000000298023224` | UV coordinate of the black endpoint. |
| `end_x` | number | `0.800000011920929` | UV coordinate of the last endpoint. Equal endpoints produce black. |
| `end_y` | number | `0.800000011920929` | UV coordinate of the last endpoint. Equal endpoints produce black. |
| `repeats` | number | `1.0` | Whole repetitions between the start and end points. |
| `peak` | number | `0.5` | White peak position within each repeat of Reflected or Rounded. |

## Example

[Open the editable example graph](../examples/axial_gradient.json) in Patachon.

![Example graph for Axial Gradient](images/axial_gradient-graph.png)

![Rendered output from Axial Gradient](images/axial_gradient-output.png)
