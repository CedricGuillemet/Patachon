# Material library, annotations, and preferences

1. Share a typed preferences model between the editor, the native API, and MCP. Validate edits before applying them; app preferences are not part of material undo.
2. Store Markdown notes as optional graph annotations rather than render passes. Draw them below nodes, move them by their exposed background and resize them by their lower-right corner. Edit their source in a Script tab. Parse Markdown in Rust with `pulldown-cmark` to avoid a second ImGui ABI and C++ bridge.
3. Inventory the linked Substance library by category. Prioritize original equivalents with a well-defined operation on Patachon's existing RGBA texture pipeline; document requirements for deferred nodes and why some do not fit.
4. Use node metadata to organize the palette and context menu. For each new built-in, validate its metadata and output, build an example through the running editor's MCP server, and link its JSON, node thumbnail, graph capture, and output image from the category index.
5. Run the Rust and rendering checks using a separate executable, config directory, and port. Commit related changes together without touching the existing example or local notes.
