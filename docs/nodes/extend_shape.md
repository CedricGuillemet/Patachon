# Extend Shape

[All built-in nodes](index.md) · [Transforms](category-transforms.md)

Extrude one perpendicular slice of the image over a distance, moving the remainder of the image aside.

![Extend Shape node](images/extend_shape.png)

**Type:** `extend_shape`. **Inputs:** `in`. **Output:** `out`.

| Parameter | Type | Default | Description |
| --- | --- | --- | --- |
| `mode` | choice | `"Both directions"` | Extrude on one side or split the length evenly across both sides. Choices: `Both directions`, `Forward`. |
| `angle` | number | `0.0` | Direction of extrusion, counterclockwise from positive X. |
| `position` | number | `0.0` | Signed offset of the source slice along the extension axis. |
| `distance` | number | `0.30000001192092896` | Total added length in UV units. |

## Example

[Open the editable example graph](../examples/extend_shape.json) in Patachon.

![Example graph for Extend Shape](images/extend_shape-graph.png)

![Rendered output from Extend Shape](images/extend_shape-output.png)
