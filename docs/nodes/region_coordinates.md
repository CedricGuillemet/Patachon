# Region Coordinates

[All built-in nodes](index.md) · [Filters](category-filters.md)

Extract local UVs, bounding dimensions, centers, or a gradient from Flood Fill regions.

![Region Coordinates node](images/region_coordinates.png)

**Type:** `region_coordinates`. **Inputs:** `labels`. **Output:** `out`.

| Parameter | Type | Default | Description |
| --- | --- | --- | --- |
| `mode` | choice | `"Local UV"` | Choose local UV, normalized bounding size, center in red and green, or a grayscale gradient. Choices: `Local UV`, `Width`, `Height`, `Max size`, `Center`, `Gradient`. |
| `seed` | number | `0.0` | Integer seed for deterministic per-region variation. |
| `angle` | number | `0.0` | Base direction in degrees. |
| `variation` | number | `0.0` | Maximum seeded angle deviation per region in degrees. |

## Example

[Open the editable example graph](../examples/region_coordinates.json) in Patachon.

![Example graph for Region Coordinates](images/region_coordinates-graph.png)

![Rendered output from Region Coordinates](images/region_coordinates-output.png)
