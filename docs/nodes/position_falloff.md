# Position Falloff

[All built-in nodes](index.md) · [Material](category-material.md)

Make a bottom-to-top mask from a baked XYZ position map, with optional variation and masking. Position alpha marks valid texels.

![Position Falloff node](images/position_falloff.png)

**Type:** `position_falloff`. **Inputs:** `position`, `variation`, `mask`. **Output:** `out`.

| Parameter | Type | Default | Description |
| --- | --- | --- | --- |
| `axis` | choice | `"Y"` | Select the position-map component used as height. Choices: `X`, `Y`, `Z`. |
| `level` | number | `0.5` | Position-map value at the middle of the transition. |
| `width` | number | `0.75` | Width in position-map units; zero makes a hard cutoff. |
| `strength` | number | `0.18000000715255737` | Scale a signed displacement from the variation input's midpoint. |
| `amount` | number | `1.0` | Maximum strength of the height mask. |
| `direction` | choice | `"White below"` | Choose which side of the transition is white. Choices: `White below`, `White above`. |

## Example

[Open the editable example graph](../examples/position_falloff.json) in Patachon.

![Example graph for Position Falloff](images/position_falloff-graph.png)

![Rendered output from Position Falloff](images/position_falloff-output.png)
