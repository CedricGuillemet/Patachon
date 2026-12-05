# Shape Mapper

[All built-in nodes](index.md) · [Transforms](category-transforms.md)

Wrap a strip of repeated input texture around a circle or a regular polygon; pixels outside the strip are transparent.

![Shape Mapper node](images/shape_mapper.png)

**Type:** `shape_mapper`. **Inputs:** `in`. **Output:** `out`.

| Parameter | Type | Default | Description |
| --- | --- | --- | --- |
| `shape` | choice | `"Circle"` | Choose a circle or a regular polygon. Choices: `Circle`, `Polygon`. |
| `segments` | number | `6.0` | Number of sides when the path is a polygon. |
| `count` | number | `12.0` | Number of input-image repetitions around the path. |
| `radius` | number | `0.3400000035762787` | Outer radius in UV units. |
| `width` | number | `0.10999999940395355` | Width of the mapped band measured in UV units. |
| `angle` | number | `0.0` | Base orientation in degrees. |

## Example

[Open the editable example graph](../examples/shape_mapper.json) in Patachon.

![Example graph for Shape Mapper](images/shape_mapper-graph.png)

![Rendered output from Shape Mapper](images/shape_mapper-output.png)
