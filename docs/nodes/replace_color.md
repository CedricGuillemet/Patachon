# Replace Color

[All built-in nodes](index.md) · [Filters](category-filters.md)

Rotate all pixel hues by the difference between two reference hues, preserving saturation, lightness, and alpha. Gray reference colors do not rotate hues.

![Replace Color node](images/replace_color.png)

**Type:** `replace_color`. **Inputs:** `in`. **Output:** `out`.

| Parameter | Type | Default | Description |
| --- | --- | --- | --- |
| `source` | rgb | `[1.0, 0.0, 0.0]` | Reference hue to rotate from. |
| `target` | rgb | `[0.0, 1.0, 0.0]` | Reference hue to rotate toward. |

## Example

[Open the editable example graph](../examples/replace_color.json) in Patachon.

![Example graph for Replace Color](images/replace_color-graph.png)

![Rendered output from Replace Color](images/replace_color-output.png)
