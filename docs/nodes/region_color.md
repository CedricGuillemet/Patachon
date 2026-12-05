# Region Color

[All built-in nodes](index.md) · [Filters](category-filters.md)

Assign each labeled region a stable color or grayscale value, optionally tinted from a reference texture at the region's anchor.

![Region Color node](images/region_color.png)

**Type:** `region_color`. **Inputs:** `labels`, `reference`. **Output:** `out`.

| Parameter | Type | Default | Description |
| --- | --- | --- | --- |
| `mode` | choice | `"Grayscale"` | Use one randomized grayscale value or independently vary RGB. Choices: `Grayscale`, `Color`. |
| `seed` | number | `0.0` | Integer seed for deterministic per-region variation. |
| `bias` | number | `0.5` | Base color without a reference. With a reference, values above or below 0.5 brighten or darken it. |
| `variation` | number | `0.5` | Maximum positive or negative offset applied per channel. |

## Example

[Open the editable example graph](../examples/region_color.json) in Patachon.

![Example graph for Region Color](images/region_color-graph.png)

![Rendered output from Region Color](images/region_color-output.png)
