# Mesh Blocks

[All built-in nodes](index.md) · [Generators](category-generators.md)

Tile alternating horizontal and vertical rectangular blocks for mesh relief. Adjust block proportions or rotate the lattice diagonally without losing seamlessness.

![Mesh Blocks node](images/mesh_blocks.png)

**Type:** `mesh_blocks`. **Inputs:** none. **Output:** `out`.

| Parameter | Type | Default | Description |
| --- | --- | --- | --- |
| `columns` | number | `6.0` | Number of alternating block pairs per axis. |
| `rows` | number | `6.0` | Number of alternating block pairs per axis. |
| `width` | number | `0.30000001192092896` | Extent across a block, relative to its lattice cell. |
| `length` | number | `0.8999999761581421` | Extent along a block, relative to its lattice cell. |
| `bevel` | number | `0.10999999940395355` | Width of the inward height ramp at each block edge. |
| `diagonal` | boolean | `false` | Rotate the lattice 45 degrees with seamless tile boundaries. |

## Example

[Open the editable example graph](../examples/mesh_blocks.json) in Patachon.

![Example graph for Mesh Blocks](images/mesh_blocks-graph.png)

![Rendered output from Mesh Blocks](images/mesh_blocks-output.png)
