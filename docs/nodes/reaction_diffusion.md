# Reaction Diffusion

[All built-in nodes](index.md) · [Filters](category-filters.md)

Simulate a two-component Gray-Scott reaction-diffusion pattern from a grayscale seed image with periodic texture boundaries.

![Reaction Diffusion node](images/reaction_diffusion.png)

**Type:** `reaction_diffusion`. **Inputs:** `in`. **Output:** `out`.

| Parameter | Type | Default | Description |
| --- | --- | --- | --- |
| `iterations` | number | `90.0` | Number of simulation steps. Zero shows the initialized state. |
| `radius` | number | `1.25` | Radius of the diffusion stencil, in output texels. |
| `contrast` | number | `1.0` | Contrast applied to luminance around midgray before seeding. |
| `feed` | number | `0.035999998450279236` | Rate at which the first component is replenished. |
| `kill` | number | `0.05999999865889549` | Rate at which the second component is removed. |

## Example

[Open the editable example graph](../examples/reaction_diffusion.json) in Patachon.

![Example graph for Reaction Diffusion](images/reaction_diffusion-graph.png)

![Rendered output from Reaction Diffusion](images/reaction_diffusion-output.png)
