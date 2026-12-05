# Checker

[All built-in nodes](index.md) · [Generators](category-generators.md)

Tile two alternating linear RGBA colors in an antialiased grid.

![Checker node](images/checker.png)

**Type:** `checker`. **Inputs:** none. **Output:** `out`.

| Parameter | Type | Default | Description |
| --- | --- | --- | --- |
| `columns` | number | `8.0` | Horizontal cell count, rounded to the nearest integer. |
| `rows` | number | `8.0` | Vertical cell count, rounded to the nearest integer. |
| `color_a` | rgba | `[0.03500000014901161, 0.03500000014901161, 0.03500000014901161, 1.0]` | Linear RGBA color of the first cell at the lower left. |
| `color_b` | rgba | `[0.9200000166893005, 0.9200000166893005, 0.9200000166893005, 1.0]` | Linear RGBA color of its neighbors. |

## Example

[Open the editable example graph](../examples/checker.json) in Patachon.

![Example graph for Checker](images/checker-graph.png)

![Rendered output from Checker](images/checker-output.png)
