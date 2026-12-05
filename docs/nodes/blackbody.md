# Blackbody

[All built-in nodes](index.md) · [Generators](category-generators.md)

Generate a normalized linear RGB swatch from a Planckian-locus chromaticity approximation. Out-of-gamut negative components are clipped.

![Blackbody node](images/blackbody.png)

**Type:** `blackbody`. **Inputs:** none. **Output:** `out`.

| Parameter | Type | Default | Description |
| --- | --- | --- | --- |
| `kelvin` | number | `3500.0` | Color temperature in kelvin. Lower values are warmer; higher values are cooler. |

## Example

[Open the editable example graph](../examples/blackbody.json) in Patachon.

![Example graph for Blackbody](images/blackbody-graph.png)

![Rendered output from Blackbody](images/blackbody-output.png)
