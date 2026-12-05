#ifdef _WIN32
#define WIN32_LEAN_AND_MEAN
#include <windows.h>
#include <stdio.h>
#include <stdlib.h>

static FILE* utf8_fopen(const char* path, const char* mode) {
    int length = MultiByteToWideChar(CP_UTF8, MB_ERR_INVALID_CHARS, path, -1, NULL, 0);
    if (!length || mode[0] != 'r') return NULL;
    wchar_t* wide = (wchar_t*)malloc((size_t)length * sizeof(wchar_t));
    if (!wide) return NULL;
    FILE* file = NULL;
    if (MultiByteToWideChar(CP_UTF8, MB_ERR_INVALID_CHARS, path, -1, wide, length)) {
        _wfopen_s(&file, wide, L"rb");
    }
    free(wide);
    return file;
}

#define fopen utf8_fopen
#endif
#define CGLTF_IMPLEMENTATION
#include "cgltf.h"
#undef fopen
#include <float.h>

typedef int (*emit_triangle)(void*, const float*);

static cgltf_accessor* attribute(const cgltf_primitive* primitive, cgltf_attribute_type type) {
    for (cgltf_size i = 0; i < primitive->attributes_count; ++i) {
        const cgltf_attribute* a = primitive->attributes + i;
        if (a->type == type && a->index == 0) return a->data;
    }
    return NULL;
}

int pata_import_gltf(const char* path, const void* bytes, size_t length,
                     emit_triangle emit, void* context) {
    cgltf_options options = {0};
    cgltf_data* data = NULL;
    cgltf_result result = bytes ? cgltf_parse(&options, bytes, length, &data)
                                : cgltf_parse_file(&options, path, &data);
    if (result != cgltf_result_success) return result;
    result = cgltf_load_buffers(&options, data, path);
    if (result == cgltf_result_success) result = cgltf_validate(data);
    if (result != cgltf_result_success) goto end;
    const cgltf_scene* scene = data->scene ? data->scene : data->scenes_count ? data->scenes : NULL;
    for (cgltf_size i = 0; i < data->nodes_count; ++i) {
        cgltf_node* node = data->nodes + i;
        if (!node->mesh) continue;
        if (scene) {
            const cgltf_node* root = node;
            while (root->parent) root = root->parent;
            cgltf_size j = 0;
            while (j < scene->nodes_count && scene->nodes[j] != root) ++j;
            if (j == scene->nodes_count) continue;
        }
        float m[16];
        cgltf_node_transform_world(node, m);
        float n[9] = {
            m[5]*m[10]-m[6]*m[9], m[6]*m[8]-m[4]*m[10], m[4]*m[9]-m[5]*m[8],
            m[9]*m[2]-m[10]*m[1], m[10]*m[0]-m[8]*m[2], m[8]*m[1]-m[9]*m[0],
            m[1]*m[6]-m[2]*m[5], m[2]*m[4]-m[0]*m[6], m[0]*m[5]-m[1]*m[4],
        };
        float sign = (m[0]*n[0]+m[1]*n[1]+m[2]*n[2]) < 0 ? -1.0f : 1.0f;
        for (cgltf_size p = 0; p < node->mesh->primitives_count; ++p) {
            const cgltf_primitive* primitive = node->mesh->primitives + p;
            if (primitive->type != cgltf_primitive_type_triangles) continue;
            cgltf_accessor* positions = attribute(primitive, cgltf_attribute_type_position);
            cgltf_accessor* uv = attribute(primitive, cgltf_attribute_type_texcoord);
            cgltf_accessor* normals = attribute(primitive, cgltf_attribute_type_normal);
            if (!positions || positions->type != cgltf_type_vec3 ||
                (uv && uv->type != cgltf_type_vec2) ||
                (normals && normals->type != cgltf_type_vec3)) {
                result = cgltf_result_invalid_gltf;
                goto end;
            }
            cgltf_size count = primitive->indices ? primitive->indices->count : positions->count;
            for (cgltf_size v = 0; v + 2 < count; v += 3) {
                float tri[24] = {0};
                for (cgltf_size k = 0; k < 3; ++k) {
                    cgltf_size slot = v + (sign < 0 && k != 0 ? 3-k : k);
                    cgltf_size index = primitive->indices ? cgltf_accessor_read_index(primitive->indices, slot) : slot;
                    float pos[3], dir[3];
                    float* out = tri + 8*k;
                    if (index >= positions->count ||
                        !cgltf_accessor_read_float(positions, index, pos, 3) ||
                        (uv && !cgltf_accessor_read_float(uv, index, out+3, 2)) ||
                        (normals && !cgltf_accessor_read_float(normals, index, dir, 3))) {
                        result = cgltf_result_invalid_gltf;
                        goto end;
                    }
                    if (!uv) out[3] = out[4] = -FLT_MAX;
                    else out[4] = 1.0f - out[4];
                    for (int axis = 0; axis < 3; ++axis) {
                        out[axis] = m[axis]*pos[0]+m[axis+4]*pos[1]+m[axis+8]*pos[2]+m[axis+12];
                        if (normals) out[axis+5] = sign*(n[axis]*dir[0]+n[axis+3]*dir[1]+n[axis+6]*dir[2]);
                    }
                }
                if (!emit(context, tri)) {
                    result = cgltf_result_out_of_memory;
                    goto end;
                }
            }
        }
    }
end:
    cgltf_free(data);
    return result;
}
