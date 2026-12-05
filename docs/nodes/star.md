# Star

[All built-in nodes](index.md) · [Generators](category-generators.md)

Generate a centered antialiased star mask with alternating outer and inner tips.

![Star node](images/star.png)

**Type:** `star`. **Inputs:** none. **Output:** `out`.

| Parameter | Type | Default | Description |
| --- | --- | --- | --- |
| `points` | number | `5.0` | Number of outer tips, rounded to an integer. |
| `radius` | number | `0.4000000059604645` | Distance in UV units from the center to each outer tip. |
| `inner_ratio` | number | `0.44999998807907104` | Inner radius divided by outer radius. |
| `angle` | number | `90.0` | Direction of the first tip in degrees counterclockwise from positive U. |

## Example

[Open the editable example graph](../examples/star.json) in Patachon.

![Example graph for Star](images/star-graph.png)

![Rendered output from Star](images/star-output.png)
