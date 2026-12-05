# Blue Noise

[All built-in nodes](index.md) · [Generators](category-generators.md)

Generate deterministic pixel-scale noise with suppressed low spatial frequencies. This is a high-pass field, not a ranked dither or sample-order texture.

![Blue Noise node](images/blue_noise.png)

**Type:** `blue_noise`. **Inputs:** none. **Output:** `out`.

| Parameter | Type | Default | Description |
| --- | --- | --- | --- |
| `seed` | number | `0.0` | Integer seed for the deterministic noise. |
| `strength` | number | `1.0` | Subtract the low-frequency neighborhood average. Zero is ordinary white noise. |

## Example

[Open the editable example graph](../examples/blue_noise.json) in Patachon.

![Example graph for Blue Noise](images/blue_noise-graph.png)

![Rendered output from Blue Noise](images/blue_noise-output.png)
