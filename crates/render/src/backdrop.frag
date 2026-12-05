#version 330 core
in vec2 uv;
out vec4 color;
void main() {
    vec2 footprint=max(fwidth(uv),vec2(0.0001));
    vec2 line=abs(fract(uv+0.5)-0.5)/footprint;
    float grid=(1.0-smoothstep(0.25,1.25,min(line.x,line.y)))
        *(1.0-smoothstep(0.21,0.65,max(footprint.x,footprint.y)));
    float fade=(1.0-smoothstep(6.0,14.0,abs(uv.x)))*(1.0-smoothstep(25.0,33.0,uv.y));
    color=vec4(mix(vec3(0.05,0.065,0.085),vec3(0.23,0.35,0.45),grid*fade*0.62),1);
}
