#version 330 core
layout(location=0) in vec3 position;
layout(location=1) in vec2 texcoord;
layout(location=2) in vec3 normal;
uniform mat4 mvp, model;
uniform int mesh;
uniform sampler2D height_tex;
uniform float height_scale;
uniform int has_height;
out vec2 uv;
out vec3 n;
out vec3 world_position;
void main() {
    uv=texcoord;
    n=mat3(model)*normal;
    float offset=has_height!=0 && mesh!=2 ? (textureLod(height_tex,uv,0.0).r-0.5)*height_scale : 0.0;
    vec3 displaced=position+normalize(normal)*offset;
    world_position=(model*vec4(displaced,1)).xyz;
    gl_Position=mesh==2 ? mvp*vec4(position.xy,0,1) : mvp*vec4(displaced,1);
}
