# Plasma

[All built-in nodes](index.md) · [Generators](category-generators.md)

Generate dark, curved valleys by folding a domain-warped Gaussian noise field. The result tiles and the disorder phase can animate it.

![Plasma node](images/plasma.png)

**Type:** `plasma`. **Inputs:** none. **Output:** `out`.

| Parameter | Type | Default | Description |
| --- | --- | --- | --- |
| `scale` | number | `8.0` | Integer number of Gaussian lattice cells per tile axis. |
| `seed` | number | `0.0` | Deterministic lattice seed, rounded to an integer. |
| `warp` | number | `0.699999988079071` | Strength of the continuous domain bend, in Gaussian lattice cells. |
| `width` | number | `0.23999999463558197` | Width of the dark valleys around the field's zero crossings. |
| `phase` | number | `0.0` | Loop the Gaussian field through a circular displacement. Zero and one match. |

## Example

[Open the editable example graph](../examples/plasma.json) in Patachon.

![Example graph for Plasma](images/plasma-graph.png)

![Rendered output from Plasma](images/plasma-output.png)
