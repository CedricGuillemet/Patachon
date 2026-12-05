# Swirl

[All built-in nodes](index.md) · [Transforms](category-transforms.md)

Twist the input in a circular region. The rotation decreases smoothly to zero at the radius.

![Swirl node](images/swirl.png)

**Type:** `swirl`. **Inputs:** `in`. **Output:** `out`.

| Parameter | Type | Default | Description |
| --- | --- | --- | --- |
| `x` | number | `0.5` | Horizontal center in normalized UV coordinates. |
| `y` | number | `0.5` | Vertical center in normalized UV coordinates, measured from the bottom. |
| `radius` | number | `0.5` | Distance in UV units beyond which the image is unchanged. |
| `angle` | number | `180.0` | Counterclockwise rotation in degrees at the center; negative angles twist clockwise. |

## Example

[Open the editable example graph](../examples/swirl.json) in Patachon.

![Example graph for Swirl](images/swirl-graph.png)

![Rendered output from Swirl](images/swirl-output.png)
