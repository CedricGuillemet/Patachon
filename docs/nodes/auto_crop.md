# Auto Crop

[All built-in nodes](index.md) · [Transforms](category-transforms.md)

Find visible content on the GPU and center, fit, or stretch its bounds into the square graph output.

![Auto Crop node](images/auto_crop.png)

**Type:** `auto_crop`. **Inputs:** `in`. **Output:** `out`.

| Parameter | Type | Default | Description |
| --- | --- | --- | --- |
| `mode` | choice | `"Fit (keep ratio)"` | Center keeps the original size; Fit keeps proportions; Fill stretches each axis independently. Choices: `Center`, `Fit (keep ratio)`, `Fill (stretch)`. |
| `detect` | choice | `"Visible RGB"` | Visible RGB measures the brightest straight channel times alpha. Alpha also includes opaque black. Choices: `Visible RGB`, `Alpha`. |
| `threshold` | number | `0.0` | Pixels at or below this value are excluded from the bounding box. |
| `filter` | choice | `"Auto"` | Auto uses nearest when centering and bilinear when resizing. Choices: `Auto`, `Nearest`, `Bilinear`. |

## Example

[Open the editable example graph](../examples/auto_crop.json) in Patachon.

![Example graph for Auto Crop](images/auto_crop-graph.png)

![Rendered output from Auto Crop](images/auto_crop-output.png)
