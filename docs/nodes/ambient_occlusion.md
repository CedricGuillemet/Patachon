# Ambient Occlusion

[All built-in nodes](index.md) · [Material](category-material.md)

Estimate occlusion from a height map. Raised surroundings darken valleys; open areas remain white.

![Ambient Occlusion node](images/ambient_occlusion.png)

**Type:** `ambient_occlusion`. **Inputs:** `in`. **Output:** `out`.

| Parameter | Type | Default | Description |
| --- | --- | --- | --- |
| `radius` | number | `24.0` | Maximum search distance at the working texture resolution. |
| `height_scale` | number | `0.11999999731779099` | Physical height of white relative to one UV unit. |
| `strength` | number | `1.0` | Multiplier for the calculated occlusion. |
| `bias` | number | `0.004999999888241291` | Ignore this small height difference before testing for occlusion. |

## Example

[Open the editable example graph](../examples/ambient_occlusion.json) in Patachon.

![Example graph for Ambient Occlusion](images/ambient_occlusion-graph.png)

![Rendered output from Ambient Occlusion](images/ambient_occlusion-output.png)
