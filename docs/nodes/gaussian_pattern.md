# Gaussian Pattern

[All built-in nodes](index.md) · [Generators](category-generators.md)

Repeat a smooth elliptical Gaussian bell, with independent width and height.

![Gaussian Pattern node](images/gaussian_pattern.png)

**Type:** `gaussian_pattern`. **Inputs:** none. **Output:** `out`.

| Parameter | Type | Default | Description |
| --- | --- | --- | --- |
| `columns` | number | `1.0` | Number of horizontal or vertical repeats, rounded to an integer. |
| `rows` | number | `1.0` | Number of horizontal or vertical repeats, rounded to an integer. |
| `sigma_x` | number | `0.18000000715255737` | Gaussian standard deviation relative to the corresponding repeat cell dimension. |
| `sigma_y` | number | `0.18000000715255737` | Gaussian standard deviation relative to the corresponding repeat cell dimension. |

## Example

[Open the editable example graph](../examples/gaussian_pattern.json) in Patachon.

![Example graph for Gaussian Pattern](images/gaussian_pattern-graph.png)

![Rendered output from Gaussian Pattern](images/gaussian_pattern-output.png)
