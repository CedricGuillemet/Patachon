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
namespace std { %template(FloatVector) vector<float>; }
%include "graph.hpp"
