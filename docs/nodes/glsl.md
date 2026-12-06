# GLSL

[All built-in nodes](index.md) · [Sources](category-sources.md)

Evaluate a GLSL 330 vec4 material(vec2 uv) function. Samplers input_a, input_b, input_c and vec2 resolution are available.

![GLSL node](images/glsl.png)

**Type:** `glsl`. **Inputs:** `in`, `b`, `c`. **Output:** `out`.

| Parameter | Type | Default | Description |
| --- | --- | --- | --- |
| `source` | text | See GLSL example below. | GLSL function source without a version directive. Invalid live edits retain the last compiling program. |

```glsl
vec4 material(vec2 uv) {
    return vec4(uv, 0.4, 1.0);
}
```

## Example

[Open the editable example graph](../examples/glsl.json) in Patachon.

![Example graph for GLSL](images/glsl-graph.png)

![Rendered output from GLSL](images/glsl-output.png)
