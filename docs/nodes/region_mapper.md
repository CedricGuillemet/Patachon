# Region Mapper

[All built-in nodes](index.md) · [Transforms](category-transforms.md)

Project a copy of the pattern into every Flood Fill region's bounding rectangle.

![Region Mapper node](images/region_mapper.png)

**Type:** `region_mapper`. **Inputs:** `labels`, `pattern`. **Output:** `out`.

| Parameter | Type | Default | Description |
| --- | --- | --- | --- |
| `seed` | number | `0.0` | Integer seed for deterministic per-region variation. |
| `scale` | number | `1.0` | Pattern size relative to each region, centered in its bounds. |
| `angle` | number | `0.0` | Base direction in degrees. |
| `variation` | number | `0.0` | Maximum seeded angle deviation per region in degrees. |

## Example

[Open the editable example graph](../examples/region_mapper.json) in Patachon.

![Example graph for Region Mapper](images/region_mapper-graph.png)

![Rendered output from Region Mapper](images/region_mapper-output.png)
