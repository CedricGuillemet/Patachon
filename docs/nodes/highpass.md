# Highpass

[All built-in nodes](index.md) · [Filters](category-filters.md)

Subtract a Gaussian low-frequency component in RGB or luminance. Cancel lighting retains chroma by applying only the luminance correction to RGB.

![Highpass node](images/highpass.png)

**Type:** `highpass`. **Inputs:** `in`. **Output:** `out`.

| Parameter | Type | Default | Description |
| --- | --- | --- | --- |
| `mode` | choice | `"RGB detail"` | Choose neutral-centered RGB or grayscale detail, or retain color while canceling low-frequency luminance. Choices: `RGB detail`, `Luminance detail`, `Cancel lighting`. |
| `radius` | number | `12.0` | Gaussian support radius in pixels. |
| `strength` | number | `1.0` | Scale the extracted detail before adding it to the output. |

## Example

[Open the editable example graph](../examples/highpass.json) in Patachon.

![Example graph for Highpass](images/highpass-graph.png)

![Rendered output from Highpass](images/highpass-output.png)
