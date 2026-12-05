# Invert

[All built-in nodes](index.md) · [Filters](category-filters.md)

Mix an input with its linear RGB inverse, preserving alpha.

![Invert node](images/invert.png)

**Type:** `invert`. **Inputs:** `in`. **Output:** `out`.

| Parameter | Type | Default | Description |
| --- | --- | --- | --- |
| `amount` | number | `1.0` | Fraction of the inverse to mix in; zero keeps the input. |

## Example

[Open the editable example graph](../examples/invert.json) in Patachon.

![Example graph for Invert](images/invert-graph.png)

![Rendered output from Invert](images/invert-output.png)
