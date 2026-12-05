# Switch

[All built-in nodes](index.md) · [Compositing](category-compositing.md)

Output exactly one of two inputs. An unconnected selected input is transparent.

![Switch node](images/switch.png)

**Type:** `switch`. **Inputs:** `a`, `b`. **Output:** `out`.

| Parameter | Type | Default | Description |
| --- | --- | --- | --- |
| `source` | choice | `"A"` | Choose the input to forward to the output. Choices: `A`, `B`. |

## Example

[Open the editable example graph](../examples/switch.json) in Patachon.

![Example graph for Switch](images/switch-graph.png)

![Rendered output from Switch](images/switch-output.png)
