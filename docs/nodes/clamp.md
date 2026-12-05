# Clamp

[All built-in nodes](index.md) · [Filters](category-filters.md)

Limit each RGB channel to the specified range, preserving alpha.

![Clamp node](images/clamp.png)

**Type:** `clamp`. **Inputs:** `in`. **Output:** `out`.

| Parameter | Type | Default | Description |
| --- | --- | --- | --- |
| `minimum` | number | `0.0` | One endpoint of the range; endpoints are sorted before use. |
| `maximum` | number | `1.0` | One endpoint of the range; endpoints are sorted before use. |

## Example

[Open the editable example graph](../examples/clamp.json) in Patachon.

![Example graph for Clamp](images/clamp-graph.png)

![Rendered output from Clamp](images/clamp-output.png)
