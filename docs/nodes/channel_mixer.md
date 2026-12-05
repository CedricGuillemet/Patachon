# Channel Mixer

[All built-in nodes](index.md) · [Filters](category-filters.md)

Remap linear RGB with three signed weight vectors. The alpha channel is unchanged.

![Channel Mixer node](images/channel_mixer.png)

**Type:** `channel_mixer`. **Inputs:** `in`. **Output:** `out`.

| Parameter | Type | Default | Description |
| --- | --- | --- | --- |
| `red` | vector3 | `[1.0, 0.0, 0.0]` | Weights for input red, green and blue, in that order. The output channel is clamped to [0, 1]. |
| `green` | vector3 | `[0.0, 1.0, 0.0]` | Weights for input red, green and blue, in that order. The output channel is clamped to [0, 1]. |
| `blue` | vector3 | `[0.0, 0.0, 1.0]` | Weights for input red, green and blue, in that order. The output channel is clamped to [0, 1]. |

## Example

[Open the editable example graph](../examples/channel_mixer.json) in Patachon.

![Example graph for Channel Mixer](images/channel_mixer-graph.png)

![Rendered output from Channel Mixer](images/channel_mixer-output.png)
