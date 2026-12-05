# Starburst

[All built-in nodes](index.md) · [Generators](category-generators.md)

Draw tapered rays from the center with seeded length and angle variation.

![Starburst node](images/starburst.png)

**Type:** `starburst`. **Inputs:** none. **Output:** `out`.

| Parameter | Type | Default | Description |
| --- | --- | --- | --- |
| `branches` | number | `15.0` | Number of rays per starburst, rounded to an integer. |
| `seed` | number | `0.0` | Integer seed for deterministic variation. |
| `radius` | number | `0.4699999988079071` | Outer radius in UV units. |
| `width` | number | `0.2199999988079071` | Angular half-width as a fraction of the separation between rays. |
| `angle` | number | `0.0` | Base orientation in degrees. |
| `jitter` | number | `0.0` | Randomize angular positions within each ray's sector. |
| `variation` | number | `0.44999998807907104` | Randomize ray lengths. |
| `tiling` | number | `1.0` | Number of starburst repeats along each axis. |

## Example

[Open the editable example graph](../examples/starburst.json) in Patachon.

![Example graph for Starburst](images/starburst-graph.png)

![Rendered output from Starburst](images/starburst-output.png)
