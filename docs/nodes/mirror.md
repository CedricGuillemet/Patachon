# Mirror

[All built-in nodes](index.md) · [Transforms](category-transforms.md)

Copy one half of the image into the other by reflecting about the UV midpoint.

![Mirror node](images/mirror.png)

**Type:** `mirror`. **Inputs:** `in`. **Output:** `out`.

| Parameter | Type | Default | Description |
| --- | --- | --- | --- |
| `source` | choice | `"Left"` | Choose which half remains unchanged; the opposite half is reflected from it. Choices: `Left`, `Right`, `Bottom`, `Top`. |

## Example

[Open the editable example graph](../examples/mirror.json) in Patachon.

![Example graph for Mirror](images/mirror-graph.png)

![Rendered output from Mirror](images/mirror-output.png)
