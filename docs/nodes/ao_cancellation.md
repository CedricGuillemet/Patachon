# AO Cancellation

[All built-in nodes](index.md) · [Material](category-material.md)

Remove estimated ambient-occlusion shading from linear base color using a separate AO map (white means unoccluded). Gain is bounded in deep shadows; transparent or missing AO leaves the base color unchanged.

![AO Cancellation node](images/ao_cancellation.png)

**Type:** `ao_cancellation`. **Inputs:** `base_color`, `ao`. **Output:** `out`.

| Parameter | Type | Default | Description |
| --- | --- | --- | --- |
| `strength` | number | `1.0` | Interpolate between the original color and the bounded inverse-AO correction. |
| `max_gain` | number | `4.0` | Cap the correction multiplier so dark or black AO cannot cause division by zero or extreme highlights. |
| `saturation` | number | `0.0` | Adjust chroma around linear luminance in proportion to the amount of AO cancelled. This does not recover clipped or fully black detail. |

## Example

[Open the editable example graph](../examples/ao_cancellation.json) in Patachon.

![Example graph for AO Cancellation](images/ao_cancellation-graph.png)

![Rendered output from AO Cancellation](images/ao_cancellation-output.png)
