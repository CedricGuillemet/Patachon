# File

[All built-in nodes](index.md) · [Sources](category-sources.md)

Load PNG, JPEG, BMP, TGA, GIF (first frame), TIFF, or WebP as a linear RGBA texture. Relative paths resolve from the material file.

![File node](images/file.png)

**Type:** `file`. **Inputs:** none. **Output:** `out`.

| Parameter | Type | Default | Description |
| --- | --- | --- | --- |
| `path` | text | `""` | Absolute path or location relative to the saved graph. |
| `fit` | choice | `"Stretch"` | Stretch fills the square, Expand preserves ratio and crops, Fit adds opaque black bars. Choices: `Stretch`, `Expand`, `Fit`. |
| `scroll_x` | number | `0.5` | Horizontal crop position in Expand mode. |
| `scroll_y` | number | `0.5` | Vertical crop position in Expand mode. |
| `color_space` | choice | `"sRGB"` | sRGB decodes the source to working linear RGB; Linear keeps source values as-is. Choices: `sRGB`, `Linear`. |

## Example

[Open the editable example graph](../examples/file.json) in Patachon.

![Example graph for File](images/file-graph.png)

![Rendered output from File](images/file-output.png)

Keep the [sample image](../examples/assets/file-example.png) at `assets/file-example.png` relative to the saved graph.
