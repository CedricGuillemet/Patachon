# Lighting Cancellation

[All built-in nodes](index.md) · [Filters](category-filters.md)

Reduce estimated lighting in linear RGB without directly blurring color. Low frequencies replace broad luminance with a target; high frequencies smooth local luminance. Both modes can also remove image detail in the selected band.

![Lighting Cancellation node](images/lighting_cancel.png)

**Type:** `lighting_cancel`. **Inputs:** `in`. **Output:** `out`.

| Parameter | Type | Default | Description |
| --- | --- | --- | --- |
| `band` | choice | `"Low frequencies"` | Low frequencies flatten broad illumination; high frequencies suppress fine luminance detail while keeping broad shading. Choices: `Low frequencies`, `High frequencies`. |
| `radius` | number | `16.0` | Gaussian support radius in pixels. A radius below half a pixel bypasses correction. |
| `strength` | number | `1.0` | Fraction of the estimated lighting to cancel. |
| `target` | number | `0.5` | Replacement luminance for low-frequency shading. Unused in High frequencies mode. |

## Example

[Open the editable example graph](../examples/lighting_cancel.json) in Patachon.

![Example graph for Lighting Cancellation](images/lighting_cancel-graph.png)

![Rendered output from Lighting Cancellation](images/lighting_cancel-output.png)
