# Scratches

[All built-in nodes](index.md) · [Generators](category-generators.md)

Scatter seeded scratches in a seamless field with optional directional spread and curvature.

![Scratches node](images/scratches.png)

**Type:** `scratches`. **Inputs:** none. **Output:** `out`.

| Parameter | Type | Default | Description |
| --- | --- | --- | --- |
| `scale` | number | `12.0` | Number of seamless lattice cells along an axis, rounded to an integer. |
| `seed` | number | `0.0` | Integer seed for deterministic variation. |
| `length` | number | `0.8999999761581421` | Maximum scratch length in lattice-cell units. |
| `width` | number | `0.03500000014901161` | Maximum thickness in lattice-cell units. |
| `angle` | number | `35.0` | Base orientation in degrees. |
| `spread` | number | `15.0` | Maximum random angle deviation in degrees. |
| `curve` | number | `0.10000000149011612` | Maximum deviation of the scratch curve in cell units. |
| `density` | number | `0.800000011920929` | Probability of placing a scratch in each cell. |

## Example

[Open the editable example graph](../examples/scratches.json) in Patachon.

![Example graph for Scratches](images/scratches-graph.png)

![Rendered output from Scratches](images/scratches-output.png)
