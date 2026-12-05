# Stripes

[All built-in nodes](index.md) · [Generators](category-generators.md)

Generate evenly spaced antialiased stripes with adjustable direction, width, and phase.

![Stripes node](images/stripes.png)

**Type:** `stripes`. **Inputs:** none. **Output:** `out`.

| Parameter | Type | Default | Description |
| --- | --- | --- | --- |
| `frequency` | number | `8.0` | Number of repeats over one UV unit, rounded to the nearest integer. |
| `angle` | number | `0.0` | Direction across the bands, in degrees counterclockwise from positive U. |
| `duty` | number | `0.5` | Fraction of each repeat that is white. |
| `phase` | number | `0.0` | Shift along the repeat as a fraction of a cycle. |

## Example

[Open the editable example graph](../examples/stripes.json) in Patachon.

![Example graph for Stripes](images/stripes-graph.png)

![Rendered output from Stripes](images/stripes-output.png)
