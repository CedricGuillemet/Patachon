# PBR Albedo Check

[All built-in nodes](index.md) · [Material](category-material.md)

Check and optionally correct linear RGB against editable material heuristics. Diagnostic colors: blue too dark, red too bright, green in range. This is not a physical validity guarantee.

![PBR Albedo Check node](images/albedo_check.png)

**Type:** `albedo_check`. **Inputs:** `base_color`, `base_metalness`. **Outputs:** `out`, `diagnostic`, `invalid`.

| Parameter | Type | Default | Description |
| --- | --- | --- | --- |
| `dielectric_min` | number | `0.029999999329447746` | Accepted linear luminance for nonmetallic texels; the two bounds are sorted. |
| `dielectric_max` | number | `0.800000011920929` | Accepted linear luminance for nonmetallic texels; the two bounds are sorted. |
| `metal_min` | number | `0.6000000238418579` | Minimum peak linear RGB reflectance for metallic texels. The upper bound is one. |
| `tolerance` | number | `0.0` | Ignore this distance outside the selected ranges. |
| `strength` | number | `1.0` | Correction strength. Does not change the diagnostic or invalid outputs. |

## Example

[Open the editable example graph](../examples/albedo_check.json) in Patachon.

![Example graph for PBR Albedo Check](images/albedo_check-graph.png)

![Rendered output from PBR Albedo Check](images/albedo_check-output.png)
