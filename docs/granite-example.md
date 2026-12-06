# Large Cliff Brown Granite

[Open the editable graph](../library/Large%20Cliff%20Brown%20Granite.json).

An original procedural approximation of rounded granite cliff plates:
warm pale-brown stone, dark mineral speckles, and green moss in the
crevices. No third-party textures or proprietary material graph are embedded.

![Displaced granite sphere](images/granite-sphere.png)

![Base color texture](images/granite-output.png)

![Editable granite graph and 4K preview in Patachon](images/granite-editor.png)

The nine nodes expose base color, height, OpenGL normal, roughness, and AO
through Material Channels. Three seeded noise generators drive plate
distortion, mineral grain, and weathering. The GLSL tabs define the rounded
cell plates, stone/moss coloring, and roughness.

Open the JSON in Patachon, select its Material Channels output, and choose
Sphere in 3D Preview. Set Height displacement around 0.45 and enable the
directional light and grid. The preview uses real vertex offsets; it is
not tessellation or parallax mapping. Sphere UVs compress at the poles,
and mesh density limits the smallest geometric details.

To regenerate through an isolated editor:

```text
python scripts/generate_granite.py --url http://127.0.0.1:17905/mcp --captures docs/images
```

This replaces that editor's graph and writes the example JSON and captures.
Do not point it at an editor containing unsaved work.
