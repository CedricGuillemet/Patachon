# Quantize

[All built-in nodes](index.md) · [Filters](category-filters.md)

Round each RGB channel to evenly spaced levels in [0, 1], preserving alpha.

![Quantize node](images/quantize.png)

**Type:** `quantize`. **Inputs:** `in`. **Output:** `out`.

| Parameter | Type | Default | Description |
| --- | --- | --- | --- |
| `levels` | number | `4.0` | Number of distinct values per RGB channel, rounded to the nearest integer. |

## Example

[Open the editable example graph](../examples/quantize.json) in Patachon.

![Example graph for Quantize](images/quantize-graph.png)

![Rendered output from Quantize](images/quantize-output.png)
