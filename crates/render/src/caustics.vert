#version 330 core
uniform sampler2D height_tex;
uniform int extent, point_light;
uniform vec4 optical;
uniform vec4 light;
out vec2 kernel_pos;
flat out float energy;

vec2 height_at(ivec2 pixel) {
    vec4 texel=texelFetch(height_tex,clamp(pixel,ivec2(0),ivec2(extent-1)),0);
    return vec2(clamp(dot(texel.rgb,vec3(0.2126,0.7152,0.0722)),0.0,1.0),texel.a);
}

float height_neighbor(ivec2 pixel, float fallback) {
    vec2 sample_value=height_at(pixel);
    return sample_value.y>0.0 ? sample_value.x : fallback;
}

void main() {
    const vec2 corners[6]=vec2[6](
        vec2(-1,-1),vec2(1,-1),vec2(1,1),vec2(-1,-1),vec2(1,1),vec2(-1,1));
    ivec2 pixel=ivec2(gl_InstanceID%extent,gl_InstanceID/extent);
    vec2 h=height_at(pixel);
    vec2 uv=(vec2(pixel)+0.5)/float(extent);
    vec3 position=vec3(uv,optical.y+h.x*optical.x);
    vec2 slope=vec2(height_neighbor(pixel+ivec2(1,0),h.x)-height_neighbor(pixel-ivec2(1,0),h.x),
        height_neighbor(pixel+ivec2(0,1),h.x)-height_neighbor(pixel-ivec2(0,1),h.x));
    vec3 normal=normalize(vec3(-slope*(0.5*float(extent)*optical.x),1.0));
    vec3 incoming=point_light!=0 ? normalize(position-light.xyz) : vec3(0,0,-1);
    vec3 ray=refract(incoming,normal,1.0/optical.z);
    kernel_pos=corners[gl_VertexID];
    energy=0.0;
    if (h.y<=0.0 || dot(incoming,normal)>=0.0 || ray.z>=-0.0001) {
        gl_Position=vec4(2,2,0,1);
        return;
    }
    vec2 hit=position.xy-ray.xy*(position.z/ray.z);
    gl_Position=vec4(2.0*(hit+kernel_pos*(optical.w/float(extent)))-1.0,0,1);
    energy=h.y*light.w/(optical.w*optical.w);
}
