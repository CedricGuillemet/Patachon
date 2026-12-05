#version 330 core
uniform sampler2D labels;
uniform int extent;
flat out vec4 bounds;

void main() {
    ivec2 at=ivec2(gl_VertexID%extent,gl_VertexID/extent);
    vec4 key=texelFetch(labels,at,0);
    vec2 seed=floor(key.rg*float(extent));
    bool valid=key.a>0.0 && all(greaterThanEqual(seed,vec2(0))) && all(lessThan(seed,vec2(extent)));
    gl_Position=valid ? vec4(2.0*(seed+0.5)/float(extent)-1.0,0,1) : vec4(2,2,0,1);
    gl_PointSize=1.0;
    bounds=vec4(vec2(at),-vec2(at));
}
