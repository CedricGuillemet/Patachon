# Region Index

[All built-in nodes](index.md) · [Filters](category-filters.md)

Assign consecutive zero-based indices to Flood Fill regions in bottom-left row order.

![Region Index node](images/region_index.png)

**Type:** `region_index`. **Inputs:** `labels`. **Output:** `out`.

| Parameter | Type | Default | Description |
| --- | --- | --- | --- |
| `mode` | choice | `"Normalized"` | Normalized divides the index by the region count. Packed RG stores the low byte in red and the high byte in green. Choices: `Normalized`, `Packed RG`. |

## Example

[Open the editable example graph](../examples/region_index.json) in Patachon.

![Example graph for Region Index](images/region_index-graph.png)

![Rendered output from Region Index](images/region_index-output.png)
