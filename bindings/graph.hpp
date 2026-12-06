#pragma once
#include "patachon.h"
#include <memory>
#include <stdexcept>
#include <string>
#include <vector>

namespace patachon {
inline void check(bool ok) {
    if (!ok) throw std::runtime_error(pata_last_error());
}

inline std::string owned_string(char *p) {
    check(p != nullptr);
    std::unique_ptr<char, decltype(&pata_string_free)> guard(p, pata_string_free);
    return std::string(p);
}

inline std::string nodes_json() { return owned_string(pata_nodes_json()); }
inline std::string parameters_json(const std::string &kind) {
    return owned_string(pata_parameters_json(kind.c_str()));
}
inline std::string get_app_options_json() { return owned_string(pata_app_get_options_json()); }
inline void set_app_options_json(const std::string &patch) {
    check(pata_app_set_options_json(patch.c_str()));
}
/* Exports material files as a C OpenGL program; returns the report JSON. */
inline std::string export_code(const std::vector<std::string> &paths, const std::string &out_dir,
                               unsigned size = 1024) {
    std::string json = "[";
    for (const auto &path : paths) {
        if (json.size() > 1) json += ',';
        json += '"';
        for (unsigned char c : path) {
            if (c == '"' || c == '\\') json += '\\';
            if (c < 32) {
                const char *hex = "0123456789abcdef";
                json += "\\u00";
                json += hex[c >> 4];
                json += hex[c & 15];
            } else {
                json += static_cast<char>(c);
            }
        }
        json += '"';
    }
    json += ']';
    return owned_string(pata_export_code(json.c_str(), out_dir.c_str(), size));
}

class Graph {
    PataGraph *graph_;

    struct Image {
        PataBuffer raw{nullptr, 0};
        ~Image() { pata_buffer_free(raw); }
        std::string bytes() const {
            return std::string(reinterpret_cast<const char *>(raw.data), raw.length);
        }
    };

public:
    Graph() : graph_(pata_graph_create()) { check(graph_ != nullptr); }
    ~Graph() { pata_graph_destroy(graph_); }
    Graph(const Graph &) = delete;
    Graph &operator=(const Graph &) = delete;

    unsigned int add_node(const std::string &type, float x = 0, float y = 0) {
        auto id = pata_graph_add_node(graph_, type.c_str(), x, y);
        check(id != 0);
        return id;
    }
    void remove_node(unsigned int id) { check(pata_graph_remove_node(graph_, id)); }
    void set_parameter_json(unsigned int id, const std::string &name, const std::string &value) {
        check(pata_graph_set_parameter(graph_, id, name.c_str(), value.c_str()));
    }
    void connect(unsigned int source, unsigned int dest, const std::string &input,
                 const std::string &output = "out") {
        check(pata_graph_connect(graph_, source, output.c_str(), dest, input.c_str()));
    }
    void set_output(unsigned int source, const std::string &port = "out") {
        check(pata_graph_set_output(graph_, source, port.c_str()));
    }
    std::string save_json() const { return owned_string(pata_graph_save_json(graph_)); }
    void load_json(const std::string &json, const std::string &directory = "") {
        check(pata_graph_load_json(graph_, json.c_str(), directory.empty() ? nullptr : directory.c_str()));
    }
    void save(const std::string &path) const { check(pata_graph_save_file(graph_, path.c_str())); }
    void load(const std::string &path) { check(pata_graph_load_file(graph_, path.c_str())); }
    std::string diagnostics_json() const { return owned_string(pata_graph_diagnostics_json(graph_)); }
    std::vector<float> bounds(unsigned int node = 0) const {
        PataRect rect{};
        check(pata_graph_bounds(graph_, node, &rect));
        return {rect.left, rect.top, rect.right, rect.bottom};
    }
    std::string node_png(unsigned int node) {
        Image image;
        check(pata_graph_node_png(graph_, node, &image.raw));
        return image.bytes();
    }
    std::string screenshot_png() {
        Image image;
        check(pata_graph_screenshot_png(graph_, nullptr, &image.raw));
        return image.bytes();
    }
    std::string screenshot_png(float x1, float y1, float x2, float y2) {
        return screenshot_png(x1, y1, x2, y2, true);
    }
    std::string screenshot_png(bool show_input_names) {
        Image image;
        check(pata_graph_screenshot_png_ex(graph_, nullptr, show_input_names, &image.raw));
        return image.bytes();
    }
    std::string screenshot_png(float x1, float y1, float x2, float y2, bool show_input_names) {
        PataRect rect{x1,y1,x2,y2};
        Image image;
        check(pata_graph_screenshot_png_ex(graph_, &rect, show_input_names, &image.raw));
        return image.bytes();
    }
};
}
