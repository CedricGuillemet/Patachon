#version 330 core
in vec2 uv;
in vec3 n;
out vec4 color;
uniform sampler2D material;
uniform int mesh;
void main() {
    vec4 c=texture(material,uv);
    float checker=mod(floor(uv.x*16.0)+floor(uv.y*16.0),2.0);
    vec3 base=mix(vec3(0.085),vec3(0.19),checker);
    vec3 rgb=mix(base, c.rgb, c.a);
    float light=mesh==2 ? 1.0 : 0.52+0.48*max(dot(normalize(n),normalize(vec3(0.5,0.9,0.65))),0.0);
    color=vec4(rgb*light,1);
}
