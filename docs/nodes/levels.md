# Levels

[All built-in nodes](index.md) · [Filters](category-filters.md)

Remap each linear RGB channel through input endpoints, gamma, and output endpoints. Connected input endpoint maps override the corresponding controls. Preserves alpha.

![Levels node](images/levels.png)

**Type:** `levels`. **Inputs:** `in`, `black_map`, `white_map`. **Output:** `out`.

| Parameter | Type | Default | Description |
| --- | --- | --- | --- |
| `input_black` | number | `0.0` | Input channel value mapped to the bottom of the curve. |
| `input_white` | number | `1.0` | Input channel value mapped to the top of the curve. |
| `gamma` | number | `1.0` | Values above one lighten the midtones; values below one darken them. |
| `output_black` | number | `0.0` | Output channel value at the bottom of the curve. |
| `output_white` | number | `1.0` | Output channel value at the top of the curve. |

## Example

[Open the editable example graph](../examples/levels.json) in Patachon.

![Example graph for Levels](images/levels-graph.png)

![Rendered output from Levels](images/levels-output.png)
