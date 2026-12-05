#version 330 core
in vec2 kernel_pos;
flat in float energy;
out vec4 color;

void main() {
    vec2 weight=max(1.0-abs(kernel_pos),0.0);
    color=vec4(vec3(energy*weight.x*weight.y),0);
}
