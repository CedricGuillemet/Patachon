# Weave

[All built-in nodes](index.md) · [Generators](category-generators.md)

Generate a seamless height map of alternating over-under threads, with optional diagonal orientation and seeded stitch distortion.

![Weave node](images/weave.png)

**Type:** `weave`. **Inputs:** none. **Output:** `out`.

| Parameter | Type | Default | Description |
| --- | --- | --- | --- |
| `columns` | number | `6.0` | Number of thread pairs along this axis, rounded to an integer. |
| `rows` | number | `6.0` | Number of thread pairs along this axis, rounded to an integer. |
| `width` | number | `0.7400000095367432` | Fraction of each thread slot occupied by the thread. |
| `relief` | number | `0.699999988079071` | Amount of rounded cross-section and crossing height variation. |
| `diagonal` | boolean | `false` | Rotate the lattice 45 degrees while preserving tileability. This increases thread density along each image axis. |
| `disorder` | number | `0.0` | Amount of smooth, seeded distortion of the stitch lattice. Zero gives a regular weave. |
| `seed` | number | `0.0` | Choose a repeatable distortion pattern when Disorder is nonzero. |

## Example

[Open the editable example graph](../examples/weave.json) in Patachon.

![Example graph for Weave](images/weave-graph.png)

![Rendered output from Weave](images/weave-output.png)
