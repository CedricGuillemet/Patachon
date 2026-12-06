# Shape

[All built-in nodes](index.md) · [Generators](category-generators.md)

Generate an opaque black-and-white mask from an antialiased signed distance field.

![Shape node](images/shape.png)

**Type:** `shape`. **Inputs:** none. **Output:** `out`.

| Parameter | Type | Default | Description |
| --- | --- | --- | --- |
| `shape` | choice | `"Rectangle"` | Signed distance shape to draw. Unequal dimensions stretch the shape. Choices: `Disk`, `Rectangle`, `NGon`, `Heart`, `Diamond`, `Capsule`. |
| `width` | number | `0.6499999761581421` | Total shape width in UV units. |
| `height` | number | `0.550000011920929` | Total shape height in UV units. |
| `x` | number | `0.5` | Horizontal center in normalized UV coordinates. |
| `y` | number | `0.5` | Vertical center in normalized UV coordinates, measured from the bottom. |
| `radius` | number | `0.07999999821186066` | Corner radius in UV units for Rectangle. |
| `softness` | number | `0.004999999888241291` | Width of the edge transition in UV units. |
| `sides` | number | `6.0` | Number of sides for NGon, rounded to the nearest integer. |

## Example

[Open the editable example graph](../examples/shape.json) in Patachon.

![Example graph for Shape](images/shape-graph.png)

![Rendered output from Shape](images/shape-output.png)
