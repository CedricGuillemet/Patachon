# Perturb

[All built-in nodes](index.md) · [Transforms](category-transforms.md)

Sample an image with U and V displaced by separate grayscale inputs. Mid-gray means zero displacement.

![Perturb node](images/perturb.png)

**Type:** `perturb`. **Inputs:** `in`, `u`, `v`. **Output:** `out`.

| Parameter | Type | Default | Description |
| --- | --- | --- | --- |
| `strength_u` | number | `0.15000000596046448` | Signed horizontal displacement in UV units at maximum input. |
| `strength_v` | number | `0.15000000596046448` | Signed vertical displacement in UV units at maximum input. |

## Example

[Open the editable example graph](../examples/perturb.json) in Patachon.

![Example graph for Perturb](images/perturb-graph.png)

![Rendered output from Perturb](images/perturb-output.png)
