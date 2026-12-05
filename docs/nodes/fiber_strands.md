# Fiber Strands

[All built-in nodes](index.md) · [Generators](category-generators.md)

Generate seamless grayscale strands for fur, fabric, or rope height detail. Straight and Wavy are continuous strand profiles; Bristle fans out tapered tufts; Loose produces broken, uneven fibers.

![Fiber Strands node](images/fiber_strands.png)

**Type:** `fiber_strands`. **Inputs:** none. **Output:** `out`.

| Parameter | Type | Default | Description |
| --- | --- | --- | --- |
| `profile` | choice | `"Straight"` | Choose straight ridges, sinusoidally bent ridges, spreading tapered tufts, or sparse broken fibers. Choices: `Straight`, `Wavy`, `Bristle`, `Loose`. |
| `direction` | choice | `"Vertical"` | Swap the across-strand and along-strand axes. Choices: `Vertical`, `Horizontal`. |
| `count` | number | `24.0` | Whole number of strands across one tile. |
| `repeats` | number | `3.0` | Whole number of repeats along the strand axis. |
| `width` | number | `0.5` | Maximum strand width as a fraction of strand spacing. |
| `disorder` | number | `0.3499999940395355` | Amount of seeded spacing, phase and brightness variation. |
| `seed` | number | `0.0` | Seed for the repeatable strand variation. |

## Example

[Open the editable example graph](../examples/fiber_strands.json) in Patachon.

![Example graph for Fiber Strands](images/fiber_strands-graph.png)

![Rendered output from Fiber Strands](images/fiber_strands-output.png)
