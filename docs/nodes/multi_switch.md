# Multi Switch

[All built-in nodes](index.md) · [Compositing](category-compositing.md)

Forward one of four inputs without blending. An unconnected selected input is transparent.

![Multi Switch node](images/multi_switch.png)

**Type:** `multi_switch`. **Inputs:** `a`, `b`, `c`, `d`. **Output:** `out`.

| Parameter | Type | Default | Description |
| --- | --- | --- | --- |
| `source` | choice | `"A"` | Choose one of the four sockets to forward. Choices: `A`, `B`, `C`, `D`. |

## Example

[Open the editable example graph](../examples/multi_switch.json) in Patachon.

![Example graph for Multi Switch](images/multi_switch-graph.png)

![Rendered output from Multi Switch](images/multi_switch-output.png)
