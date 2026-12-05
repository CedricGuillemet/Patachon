# Polygon Slices

[All built-in nodes](index.md) · [Generators](category-generators.md)

Generate a regular polygon as a solid mask or gradient. Separate or shrink its triangular slices and tile the result.

![Polygon Slices node](images/polygon_slices.png)

**Type:** `polygon_slices`. **Inputs:** none. **Output:** `out`.

| Parameter | Type | Default | Description |
| --- | --- | --- | --- |
| `profile` | choice | `"Solid"` | Solid is flat white. Raised lightens toward each slice tip; Recessed reverses that gradient. Choices: `Solid`, `Raised`, `Recessed`. |
| `sides` | number | `6.0` | Integer number of sides and triangle slices. |
| `radius` | number | `0.41999998688697815` | Maximum radius about the tile center, including separation. |
| `angle` | number | `0.0` | Counterclockwise rotation in degrees. |
| `tiles` | number | `1.0` | Whole tiles repeated along each axis. |
| `explode` | number | `0.0` | Move the slices outward while keeping them within the outer radius. |
| `slice_size` | number | `1.0` | Scale each triangle around its centroid. |
| `curve` | number | `0.0` | Controls the steepness of the gradient without changing the silhouette. |
| `gradient` | number | `1.0` | Mix the selected ramp with solid white; ignored in Solid. |

## Example

[Open the editable example graph](../examples/polygon_slices.json) in Patachon.

![Example graph for Polygon Slices](images/polygon_slices-graph.png)

![Rendered output from Polygon Slices](images/polygon_slices-output.png)
