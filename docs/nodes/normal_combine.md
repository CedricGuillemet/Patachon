# Normal Combine

[All built-in nodes](index.md) · [Material](category-material.md)

Layer tangent-space OpenGL normal maps with reoriented normal mapping, or blend decoded directions. Unconnected or transparent inputs are treated as neutral.

![Normal Combine node](images/normal_combine.png)

**Type:** `normal_combine`. **Inputs:** `base`, `detail`, `mask`. **Output:** `out`.

| Parameter | Type | Default | Description |
| --- | --- | --- | --- |
| `mode` | choice | `"Reoriented"` | Reoriented rotates detail into the base frame. Blend computes and renormalizes the weighted average. Choices: `Reoriented`, `Blend`. |
| `strength` | number | `1.0` | Detail strength, multiplied by the mask's covered luminance when one is connected. |

## Example

[Open the editable example graph](../examples/normal_combine.json) in Patachon.

![Example graph for Normal Combine](images/normal_combine-graph.png)

![Rendered output from Normal Combine](images/normal_combine-output.png)
