# Symmetry

[All built-in nodes](index.md) · [Transforms](category-transforms.md)

Fold the image across an axis, diagonal, corner, or octant. Transfer modes combine the reflected sample with the original on the folded side only.

![Symmetry node](images/symmetry.png)

**Type:** `symmetry`. **Inputs:** `in`. **Output:** `out`.

| Parameter | Type | Default | Description |
| --- | --- | --- | --- |
| `geometry` | choice | `"Vertical"` | Vertical keeps the left half, Horizontal the bottom half. Diagonals keep the side below the line. Vertical reversed also flips V on the folded side. Choices: `Vertical`, `Horizontal`, `Rising diagonal`, `Falling diagonal`, `Vertical reversed`, `Corner`, `Diagonal corner`, `Octant`. |
| `transfer` | choice | `"Copy"` | Mix in reflected RGBA with Copy. Other modes combine straight RGB and keep original alpha. Add / Subtract adds twice the reflected RGB minus one; arithmetic is not clamped. Choices: `Copy`, `Add`, `Subtract`, `Multiply`, `Add / Subtract`, `Max`, `Min`. |
| `amount` | number | `1.0` | Interpolate from the untouched image to the chosen transfer. |
| `side` | choice | `"Default"` | Reverse the source half for the first fold. Choices: `Default`, `Opposite`. |
| `corner_side` | choice | `"Default"` | Reverse the source half for the second fold in Corner, Diagonal corner, or Octant. Choices: `Default`, `Opposite`. |

## Example

[Open the editable example graph](../examples/symmetry.json) in Patachon.

![Example graph for Symmetry](images/symmetry-graph.png)

![Rendered output from Symmetry](images/symmetry-output.png)
