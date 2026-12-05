# Material Selector

[All built-in nodes](index.md) · [Material](category-material.md)

Make a union mask for up to four colors in a material ID map. The graph texels are read without interpolation, but upstream resampling cannot be undone.

![Material Selector node](images/material_selector.png)

**Type:** `material_selector`. **Inputs:** `id_map`. **Output:** `out`.

| Parameter | Type | Default | Description |
| --- | --- | --- | --- |
| `count` | number | `1.0` | Number of enabled swatches, from the first one onward. |
| `id_a` | rgb | `[1.0, 0.0, 0.0]` | ID color in the position-independent color encoding of the ID map. |
| `id_b` | rgb | `[0.0, 1.0, 0.0]` | ID color in the position-independent color encoding of the ID map. |
| `id_c` | rgb | `[0.0, 0.0, 1.0]` | ID color in the position-independent color encoding of the ID map. |
| `id_d` | rgb | `[1.0, 1.0, 0.0]` | ID color in the position-independent color encoding of the ID map. |
| `tolerance` | number | `0.009999999776482582` | Maximum RGB channel difference that still matches fully. |
| `fade` | number | `0.0` | Additional RGB distance over which to fade a near match to zero. |

## Example

[Open the editable example graph](../examples/material_selector.json) in Patachon.

![Example graph for Material Selector](images/material_selector-graph.png)

![Rendered output from Material Selector](images/material_selector-output.png)
