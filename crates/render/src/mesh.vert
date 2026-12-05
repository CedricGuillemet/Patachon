#version 330 core
layout(location=0) in vec3 position;
layout(location=1) in vec2 texcoord;
layout(location=2) in vec3 normal;
uniform mat4 mvp, model;
uniform int mesh;
out vec2 uv;
out vec3 n;
void main() {
    uv=texcoord;
    n=mat3(model)*normal;
    gl_Position=mesh==2 ? vec4(position.xy*0.88,0,1) : mvp*vec4(position,1);
}
