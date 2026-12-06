#version 330 core
in vec2 uv;
in vec3 world_position;
out vec4 color;
uniform vec3 grid_color;
uniform vec3 grid_fill_color;
uniform float grid_line_thickness;
uniform sampler2D shadow_tex;
uniform mat4 light_matrix;
uniform int shadow_enabled;
uniform float shadow_softness, light_intensity;
float lines(float spacing, float width) {
    vec2 g=uv/spacing;
    vec2 footprint=max(fwidth(g),vec2(0.0001));
    vec2 line=abs(fract(g+0.5)-0.5)/footprint;
    return (1.0-smoothstep(width,width+0.85,min(line.x,line.y)))
        *(1.0-smoothstep(0.21,0.65,max(footprint.x,footprint.y)));
}
float visibility() {
    if(shadow_enabled==0) return 1.0;
    vec4 projected=light_matrix*vec4(world_position,1.0);
    vec3 q=projected.xyz/projected.w*0.5+0.5;
    if(any(lessThan(q,vec3(0))) || any(greaterThan(q,vec3(1)))) return 1.0;
    vec2 texel=1.0/vec2(textureSize(shadow_tex,0));
    float result=0.0;
    for(int y=-2;y<=2;y++) for(int x=-2;x<=2;x++) {
        float depth=texture(shadow_tex,q.xy+vec2(x,y)*texel*shadow_softness).r;
        result+=step(q.z-0.0015,depth);
    }
    return result/25.0;
}
void main() {
    float grid=max(lines(1.0,0.15*grid_line_thickness)*0.30,
                   lines(5.0,0.55*grid_line_thickness)*0.68);
    float fade=(1.0-smoothstep(6.0,14.0,abs(uv.x)))*(1.0-smoothstep(25.0,33.0,uv.y));
    float shade=mix(1.0,visibility(),0.65*clamp(light_intensity,0.0,1.0));
    color=vec4(mix(grid_fill_color,grid_color,grid*fade)*shade,1);
}
