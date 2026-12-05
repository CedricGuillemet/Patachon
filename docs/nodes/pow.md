# Power

[All built-in nodes](index.md) · [Filters](category-filters.md)

Raise each nonnegative RGB channel to a power, preserving alpha.

![Power node](images/pow.png)

**Type:** `pow`. **Inputs:** `in`. **Output:** `out`.

| Parameter | Type | Default | Description |
| --- | --- | --- | --- |
| `exponent` | number | `1.0` | Values above one darken midtones; positive exponents below one brighten them. |

## Example

[Open the editable example graph](../examples/pow.json) in Patachon.

![Example graph for Power](images/pow-graph.png)

![Rendered output from Power](images/pow-output.png)
