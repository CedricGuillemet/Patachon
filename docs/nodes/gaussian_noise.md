# Gaussian Noise

[All built-in nodes](index.md) · [Generators](category-generators.md)

Generate seamless smooth noise by interpolating normally distributed lattice values.

![Gaussian Noise node](images/gaussian_noise.png)

**Type:** `gaussian_noise`. **Inputs:** none. **Output:** `out`.

| Parameter | Type | Default | Description |
| --- | --- | --- | --- |
| `seed` | number | `0.0` | Deterministic lattice seed, rounded to an integer. |
| `scale` | number | `8.0` | Number of lattice cells across the tile, rounded to an integer. |
| `deviation` | number | `0.23000000417232513` | Standard deviation of lattice samples before interpolation. Zero produces middle gray. |

## Example

[Open the editable example graph](../examples/gaussian_noise.json) in Patachon.

![Example graph for Gaussian Noise](images/gaussian_noise-graph.png)

![Rendered output from Gaussian Noise](images/gaussian_noise-output.png)
