# Crystal Noise

[All built-in nodes](index.md) · [Generators](category-generators.md)

Generate angular cellular facets or sharp creases on a seamless lattice.

![Crystal Noise node](images/crystal_noise.png)

**Type:** `crystal_noise`. **Inputs:** none. **Output:** `out`.

| Parameter | Type | Default | Description |
| --- | --- | --- | --- |
| `mode` | choice | `"Facets"` | Show distance to the closest angular facet, or emphasize the boundaries between facets. Choices: `Facets`, `Creases`. |
| `scale` | number | `10.0` | Number of seamless lattice cells along an axis, rounded to an integer. |
| `seed` | number | `0.0` | Integer seed for deterministic variation. |
| `jitter` | number | `0.6499999761581421` | Vary the feature positions inside each lattice cell. |

## Example

[Open the editable example graph](../examples/crystal_noise.json) in Patachon.

![Example graph for Crystal Noise](images/crystal_noise-graph.png)

![Rendered output from Crystal Noise](images/crystal_noise-output.png)
