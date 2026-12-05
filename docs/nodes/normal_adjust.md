# Normal Adjust

[All built-in nodes](index.md) · [Material](category-material.md)

Renormalize an RGB-encoded tangent-space normal or flip its X and/or Y direction. Preserves alpha.

![Normal Adjust node](images/normal_adjust.png)

**Type:** `normal_adjust`. **Inputs:** `in`. **Output:** `out`.

| Parameter | Type | Default | Description |
| --- | --- | --- | --- |
| `operation` | choice | `"Normalize"` | Decode, adjust, then encode a tangent-space vector. Normalize maps near-zero vectors to +Z; flips leave the other components unchanged. Choices: `Normalize`, `Invert X`, `Invert Y`, `Invert X and Y`. |

## Example

[Open the editable example graph](../examples/normal_adjust.json) in Patachon.

![Example graph for Normal Adjust](images/normal_adjust-graph.png)

![Rendered output from Normal Adjust](images/normal_adjust-output.png)
