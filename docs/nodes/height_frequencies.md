# Height Frequencies

[All built-in nodes](index.md) · [Filters](category-filters.md)

Separate a normalized height map into a smooth Gaussian base and a fine residual, both as grayscale textures. Detail is centered on midgray; reconstruct height as coarse + 2 × detail − 1. Both outputs retain the input alpha.

![Height Frequencies node](images/height_frequencies.png)

**Type:** `height_frequencies`. **Inputs:** `in`. **Outputs:** `coarse`, `detail`.

| Parameter | Type | Default | Description |
| --- | --- | --- | --- |
| `radius` | number | `16.0` | Gaussian support radius in pixels. Zero preserves the input height on coarse and yields neutral midgray detail. |

## Example

[Open the editable example graph](../examples/height_frequencies.json) in Patachon.

![Example graph for Height Frequencies](images/height_frequencies-graph.png)

![Rendered output from Height Frequencies](images/height_frequencies-output.png)
