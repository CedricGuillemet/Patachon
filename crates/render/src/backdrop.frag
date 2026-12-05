#version 330 core
in vec2 uv;
out vec4 color;
uniform vec3 grid_color;
float lines(float spacing, float width) {
    vec2 g=uv/spacing;
    vec2 footprint=max(fwidth(g),vec2(0.0001));
    vec2 line=abs(fract(g+0.5)-0.5)/footprint;
    return (1.0-smoothstep(width,width+0.85,min(line.x,line.y)))
        *(1.0-smoothstep(0.21,0.65,max(footprint.x,footprint.y)));
}
void main() {
    float grid=max(lines(1.0,0.15)*0.30,lines(5.0,0.55)*0.68);
    float fade=(1.0-smoothstep(6.0,14.0,abs(uv.x)))*(1.0-smoothstep(25.0,33.0,uv.y));
    color=vec4(mix(vec3(0.95,0.935,0.915),grid_color,grid*fade),1);
}
