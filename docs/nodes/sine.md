# Sine

[All built-in nodes](index.md) · [Generators](category-generators.md)

Generate an opaque sine wave remapped from -1..1 to 0..1.

![Sine node](images/sine.png)

**Type:** `sine`. **Inputs:** none. **Output:** `out`.

| Parameter | Type | Default | Description |
| --- | --- | --- | --- |
| `frequency` | number | `4.0` | Cycles over one UV unit along the wave direction. |
| `orientation` | number | `0.0` | Wave direction in degrees, counterclockwise from positive U. |

## Example

[Open the editable example graph](../examples/sine.json) in Patachon.

![Example graph for Sine](images/sine-graph.png)

![Rendered output from Sine](images/sine-output.png)
