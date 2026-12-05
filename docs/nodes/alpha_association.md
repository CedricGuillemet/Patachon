# Alpha Association

[All built-in nodes](index.md) · [Filters](category-filters.md)

Convert RGB between straight and premultiplied alpha. Downstream nodes still expect straight alpha unless you convert back.

![Alpha Association node](images/alpha_association.png)

**Type:** `alpha_association`. **Inputs:** `in`. **Output:** `out`.

| Parameter | Type | Default | Description |
| --- | --- | --- | --- |
| `direction` | choice | `"Straight to premultiplied"` | Multiply RGB by alpha or divide it out. A zero-alpha pixel becomes transparent black when divided. Choices: `Straight to premultiplied`, `Premultiplied to straight`. |

## Example

[Open the editable example graph](../examples/alpha_association.json) in Patachon.

![Example graph for Alpha Association](images/alpha_association-graph.png)

![Rendered output from Alpha Association](images/alpha_association-output.png)
