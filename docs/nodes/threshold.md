# Threshold

[All built-in nodes](index.md) · [Filters](category-filters.md)

Convert input luminance into a hard or smoothly ramped mask.

![Threshold node](images/threshold.png)

**Type:** `threshold`. **Inputs:** `in`. **Output:** `out`.

| Parameter | Type | Default | Description |
| --- | --- | --- | --- |
| `level` | number | `0.5` | Input luminance at the midpoint of the threshold. |
| `smoothness` | number | `0.03500000014901161` | Half the transition width around the threshold. |

## Example

[Open the editable example graph](../examples/threshold.json) in Patachon.

![Example graph for Threshold](images/threshold-graph.png)

![Rendered output from Threshold](images/threshold-output.png)
