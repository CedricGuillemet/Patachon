# Sharpen

[All built-in nodes](index.md) · [Filters](category-filters.md)

Increase local linear RGB contrast using alpha-weighted neighbors, preserving alpha.

![Sharpen node](images/sharpen.png)

**Type:** `sharpen`. **Inputs:** `in`. **Output:** `out`.

| Parameter | Type | Default | Description |
| --- | --- | --- | --- |
| `radius` | number | `1.0` | Distance to neighboring samples in texture pixels. |
| `amount` | number | `1.0` | Multiplier for the local contrast correction; zero keeps the input. |

## Example

[Open the editable example graph](../examples/sharpen.json) in Patachon.

![Example graph for Sharpen](images/sharpen-graph.png)

![Rendered output from Sharpen](images/sharpen-output.png)
