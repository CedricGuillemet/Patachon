# Skew

[All built-in nodes](index.md) · [Transforms](category-transforms.md)

Shear the image about a horizontal or vertical alignment point.

![Skew node](images/skew.png)

**Type:** `skew`. **Inputs:** `in`. **Output:** `out`.

| Parameter | Type | Default | Description |
| --- | --- | --- | --- |
| `axis` | choice | `"Horizontal"` | Horizontal moves each row; Vertical moves each column. Choices: `Horizontal`, `Vertical`. |
| `amount` | number | `0.4000000059604645` | Total signed displacement between opposite sides, in UV units. |
| `align` | choice | `"Center"` | The reference point stays fixed while the opposite sides shear. Choices: `Center`, `Top left`, `Bottom right`. |
| `boundary` | choice | `"Transparent"` | How source coordinates outside the texture are sampled. Choices: `Transparent`, `Repeat`, `Clamp`. |

## Example

[Open the editable example graph](../examples/skew.json) in Patachon.

![Example graph for Skew](images/skew-graph.png)

![Rendered output from Skew](images/skew-output.png)
