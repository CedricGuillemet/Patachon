# Scatter Mask

[All built-in nodes](index.md) · [Filters](category-filters.md)

Extract a pattern class from Stamp Scatter instances, optionally hiding whole instances at random.

![Scatter Mask node](images/scatter_mask.png)

**Type:** `scatter_mask`. **Inputs:** `instances`. **Output:** `out`.

| Parameter | Type | Default | Description |
| --- | --- | --- | --- |
| `pattern` | choice | `"All"` | Restrict the output to the selected stamp pattern. Choices: `All`, `A`, `B`. |
| `density` | number | `1.0` | Chance of preserving an entire instance. |
| `seed` | number | `0.0` | Coverage multiplier for this input layer. |
| `mode` | choice | `"Soft"` | Soft uses the topmost stamp's original alpha. Binary makes any covered pixel white. Choices: `Soft`, `Binary`. |

## Example

[Open the editable example graph](../examples/scatter_mask.json) in Patachon.

![Example graph for Scatter Mask](images/scatter_mask-graph.png)

![Rendered output from Scatter Mask](images/scatter_mask-output.png)
