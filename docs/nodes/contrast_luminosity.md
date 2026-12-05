# Contrast / Luminosity

[All built-in nodes](index.md) · [Filters](category-filters.md)

Scale linear RGB around middle gray, apply a brightness offset, and clamp to [0, 1]. Preserves alpha.

![Contrast / Luminosity node](images/contrast_luminosity.png)

**Type:** `contrast_luminosity`. **Inputs:** `in`. **Output:** `out`.

| Parameter | Type | Default | Description |
| --- | --- | --- | --- |
| `contrast` | number | `1.0` | Scale around 0.5. One leaves contrast unchanged; zero flattens it. |
| `luminosity` | number | `0.0` | RGB offset to apply after changing contrast. |

## Example

[Open the editable example graph](../examples/contrast_luminosity.json) in Patachon.

![Example graph for Contrast / Luminosity](images/contrast_luminosity-graph.png)

![Rendered output from Contrast / Luminosity](images/contrast_luminosity-output.png)
