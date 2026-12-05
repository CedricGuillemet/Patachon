# Alpha Merge

[All built-in nodes](index.md) · [Compositing](category-compositing.md)

Keep straight RGB from the color input and replace its alpha with the mask input's linear luminance times coverage. Without a mask, keep the original alpha.

![Alpha Merge node](images/alpha_merge.png)

**Type:** `alpha_merge`. **Inputs:** `in`, `alpha`. **Output:** `out`.

## Example

[Open the editable example graph](../examples/alpha_merge.json) in Patachon.

![Example graph for Alpha Merge](images/alpha_merge-graph.png)

![Rendered output from Alpha Merge](images/alpha_merge-output.png)
