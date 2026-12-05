# Clone Image

[All built-in nodes](index.md) · [Transforms](category-transforms.md)

Offset a copy of the source and composite it back over the original. The optional destination mask limits the copy; unconnected means fully enabled.

![Clone Image node](images/clone_image.png)

**Type:** `clone_image`. **Inputs:** `in`, `mask`. **Output:** `out`.

| Parameter | Type | Default | Description |
| --- | --- | --- | --- |
| `x` | number | `0.20000000298023224` | Move the result right or up in UV units. Tile-Safe Transform rounds the shift to whole graph texels. |
| `y` | number | `0.20000000298023224` | Move the result right or up in UV units. Tile-Safe Transform rounds the shift to whole graph texels. |
| `opacity` | number | `1.0` | Scale the clone alpha before compositing it over the original. |
| `blur` | number | `0.0` | Radius of the nine-tap softening filter on the destination mask. |

## Example

[Open the editable example graph](../examples/clone_image.json) in Patachon.

![Example graph for Clone Image](images/clone_image-graph.png)

![Rendered output from Clone Image](images/clone_image-output.png)
