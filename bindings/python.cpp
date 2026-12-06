#include "graph.hpp"
#include <pybind11/pybind11.h>
#include <pybind11/stl.h>

namespace py = pybind11;
using patachon::Graph;

PYBIND11_MODULE(patachon, m) {
    auto json = py::module_::import("json");
    m.def("nodes", [json] { return json.attr("loads")(patachon::nodes_json()); });
    m.def("parameters", [json](const std::string &kind) {
        return json.attr("loads")(patachon::parameters_json(kind));
    });
    m.def("get_app_options", [json] { return json.attr("loads")(patachon::get_app_options_json()); });
    m.def("set_app_options", [json](py::dict patch) {
        patachon::set_app_options_json(json.attr("dumps")(patch).cast<std::string>());
    }, py::arg("patch"));
    m.def("export_code", [json](const std::vector<std::string> &paths, const std::string &out_dir, unsigned size) {
        return json.attr("loads")(patachon::export_code(paths, out_dir, size));
    }, py::arg("paths"), py::arg("out_dir"), py::arg("size")=1024);
    py::class_<Graph>(m,"Graph")
        .def(py::init<>())
        .def("add_node", &Graph::add_node, py::arg("type"), py::arg("x")=0, py::arg("y")=0)
        .def("remove_node", &Graph::remove_node)
        .def("set_parameter", [json](Graph &g, unsigned id, const std::string &key, py::object v) {
            g.set_parameter_json(id,key,json.attr("dumps")(v).cast<std::string>());
        })
        .def("connect", &Graph::connect, py::arg("source"), py::arg("dest"), py::arg("input"), py::arg("output")="out")
        .def("set_output", &Graph::set_output, py::arg("node"), py::arg("port")="out")
        .def("save_json",&Graph::save_json)
        .def("load_json",&Graph::load_json, py::arg("json"), py::arg("directory")="")
        .def("save",&Graph::save)
        .def("load",&Graph::load)
        .def("diagnostics", [json](const Graph &g) { return json.attr("loads")(g.diagnostics_json()); })
        .def("bounds",&Graph::bounds,py::arg("node")=0)
        .def("node_png",[](Graph &g,unsigned node){return py::bytes(g.node_png(node));})
        .def("screenshot_png",[](Graph &g,py::object bounds,bool show_input_names) {
            if (bounds.is_none()) return py::bytes(g.screenshot_png(show_input_names));
            const auto p=bounds.cast<std::array<float,4>>();
            return py::bytes(g.screenshot_png(p[0],p[1],p[2],p[3],show_input_names));
        },py::arg("bounds")=py::none(),py::arg("show_input_names")=true);
}
