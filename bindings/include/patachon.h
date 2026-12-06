#ifndef PATACHON_H
#define PATACHON_H
#include <stddef.h>
#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

typedef struct PataGraph PataGraph;
typedef struct PataRect { float left, top, right, bottom; } PataRect;
typedef struct PataBuffer { uint8_t *data; size_t length; } PataBuffer;

/* All strings are NUL-terminated UTF-8. Never alias or concurrently access a
   graph handle; thread-affine rendering must happen on one graphics-capable
   thread (main thread on macOS), with no other current OpenGL context.
   Status functions return 1 for success or 0 for error. Returned pointers and
   node IDs are null/zero on error. Read the thread-local error immediately.
   Caller supplies writable out parameters; outputs are unchanged on failure.
   Buffers and owned strings must be freed by this library, not free(). */
const char *pata_last_error(void);
PataGraph *pata_graph_create(void);
void pata_graph_destroy(PataGraph *);
void pata_string_free(char *);
void pata_buffer_free(PataBuffer);

/* Read or patch options.json in PATACHON_CONFIG_DIR (or the platform default).
   No graph, editor, or OpenGL context is needed. Set accepts a partial JSON
   object; omitted fields stay unchanged. Invalid changes are not saved.
   Close the editor and coordinate other writers before calling Set. It does
   not update an already running editor; use set_app_options over MCP for that.
   Get returns an owned string (free with pata_string_free); a missing file
   returns defaults. To re-enable MCP, set mcp_enabled to true before
   launching the editor. */
char *pata_app_get_options_json(void);
int32_t pata_app_set_options_json(const char *json_patch);

int32_t pata_graph_load_json(PataGraph *, const char *json, const char *base_directory);
char *pata_graph_save_json(PataGraph *);
int32_t pata_graph_load_file(PataGraph *, const char *path);
int32_t pata_graph_save_file(PataGraph *, const char *path);
char *pata_nodes_json(void);
char *pata_parameters_json(const char *type);
/* Exports material JSON files (paths_json: JSON array of paths) as a C OpenGL program in
   out_dir; size is the texture size (0 = 1024). Returns the report JSON. */
char *pata_export_code(const char *paths_json, const char *out_dir, uint32_t size);
char *pata_graph_diagnostics_json(PataGraph *);
uint32_t pata_graph_add_node(PataGraph *, const char *type, float x, float y);
int32_t pata_graph_remove_node(PataGraph *, uint32_t node);
int32_t pata_graph_set_parameter(PataGraph *, uint32_t node, const char *key, const char *json_value);
int32_t pata_graph_connect(PataGraph *, uint32_t source, const char *output,
                           uint32_t dest, const char *input);
int32_t pata_graph_set_output(PataGraph *, uint32_t node, const char *port);

/* Bounds are canvas units (left/top inclusive); node=0 selects the whole
   graph. An empty graph has zero bounds. Screenshot clip=NULL fits content.
   PNG images are top-down straight RGBA8. Numeric RGB is linear, not sRGB.
   If a loaded graph is broken, its failed nodes return a diagnostic tile;
   other node outputs are unavailable until the error is resolved. */
int32_t pata_graph_bounds(PataGraph *, uint32_t node, PataRect *out);
int32_t pata_graph_node_png(PataGraph *, uint32_t node, PataBuffer *out);
int32_t pata_graph_screenshot_png(PataGraph *, const PataRect *clip, PataBuffer *out);
int32_t pata_graph_screenshot_png_ex(PataGraph *, const PataRect *clip, int32_t show_input_names, PataBuffer *out);

#ifdef __cplusplus
}
#endif
#endif
