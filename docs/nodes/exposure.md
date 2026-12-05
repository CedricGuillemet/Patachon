# Exposure

[All built-in nodes](index.md) · [Filters](category-filters.md)

Multiply linear RGB by two raised to the exposure in stops. Keeps alpha and HDR values within the finite half-float graph range.

![Exposure node](images/exposure.png)

**Type:** `exposure`. **Inputs:** `in`. **Output:** `out`.

| Parameter | Type | Default | Description |
| --- | --- | --- | --- |
| `stops` | number | `1.0` | One stop doubles linear intensity; minus one halves it. Zero is a passthrough. |

## Example

[Open the editable example graph](../examples/exposure.json) in Patachon.

![Example graph for Exposure](images/exposure-graph.png)

![Rendered output from Exposure](images/exposure-output.png)
