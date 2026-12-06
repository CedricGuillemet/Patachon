%module patachon_lua
%{
#include "graph.hpp"
%}
%include <std_string.i>
%include <std_vector.i>
%include <exception.i>

%exception {
    try { $action }
    catch (const std::exception &error) { SWIG_exception(SWIG_RuntimeError,error.what()); }
}
namespace std { %template(FloatVector) vector<float>; %template(StringVector) vector<std::string>; }
%ignore patachon::get_app_options_json;
%ignore patachon::set_app_options_json;
%include "graph.hpp"

%ignore patachon::LuaOptionsResult;
%rename(get_app_options_json) patachon::lua_get_app_options_json;
%rename(set_app_options_json) patachon::lua_set_app_options_json;
%typemap(out) patachon::LuaOptionsResult {
    if (!$1.ok) {
        lua_pushnil(L);
        lua_pushlstring(L, $1.text.data(), $1.text.size());
        SWIG_arg += 2;
    } else {
        if ($1.text.empty()) lua_pushboolean(L, 1);
        else lua_pushlstring(L, $1.text.data(), $1.text.size());
        ++SWIG_arg;
    }
}
%inline %{
namespace patachon {
struct LuaOptionsResult {
    bool ok;
    std::string text;
};
LuaOptionsResult lua_get_app_options_json() {
    char *value = pata_app_get_options_json();
    if (!value) return {false, pata_last_error()};
    return {true, owned_string(value)};
}
LuaOptionsResult lua_set_app_options_json(const std::string &patch) {
    if (!pata_app_set_options_json(patch.c_str())) return {false, pata_last_error()};
    return {true, {}};
}
/* Lua-friendly export: paths_json is a JSON array of material paths; returns the report JSON. */
LuaOptionsResult export_code_json(const std::string &paths_json, const std::string &out_dir,
                                  unsigned size = 1024) {
    char *report = pata_export_code(paths_json.c_str(), out_dir.c_str(), size);
    if (!report) return {false, pata_last_error()};
    return {true, owned_string(report)};
}
}
%}
