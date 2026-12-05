# Dielectric F0

[All built-in nodes](index.md) · [Material](category-material.md)

Compute normal-incidence reflectance from the ratio of two non-absorbing indices of refraction. Material indices are illustrative and can vary by wavelength.

![Dielectric F0 node](images/dielectric_f0.png)

**Type:** `dielectric_f0`. **Inputs:** `ior_map`. **Output:** `out`.

| Parameter | Type | Default | Description |
| --- | --- | --- | --- |
| `preset` | choice | `"Custom"` | Use a representative IOR or the custom IOR. A connected IOR map overrides both. Choices: `Custom`, `Water`, `Ice`, `Glass`, `Acrylic`. |
| `ior` | number | `1.5` | Custom transmitted index. A connected map scales grayscale [0,1] to IOR [1,5]. |
| `incident` | number | `1.0` | Index of the medium the light originates in. Air is approximately one. |

## Example

[Open the editable example graph](../examples/dielectric_f0.json) in Patachon.

![Example graph for Dielectric F0](images/dielectric_f0-graph.png)

![Rendered output from Dielectric F0](images/dielectric_f0-output.png)
