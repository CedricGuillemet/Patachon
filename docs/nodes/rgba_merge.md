# RGBA Merge

[All built-in nodes](index.md) · [Compositing](category-compositing.md)

Pack four images into straight RGBA using each input's alpha-weighted linear luminance. Missing RGB is black; missing alpha is one.

![RGBA Merge node](images/rgba_merge.png)

**Type:** `rgba_merge`. **Inputs:** `r`, `g`, `b`, `a`. **Output:** `out`.

## Example

[Open the editable example graph](../examples/rgba_merge.json) in Patachon.

![Example graph for RGBA Merge](images/rgba_merge-graph.png)

![Rendered output from RGBA Merge](images/rgba_merge-output.png)
