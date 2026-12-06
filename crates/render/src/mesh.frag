#version 330 core
in vec2 uv;
in vec3 n;
in vec3 world_position;
out vec4 color;
uniform sampler2D material;
uniform sampler2D normal_tex, roughness_tex, ao_tex, emission_tex;
uniform int has_normal, has_roughness, has_ao, has_emission;
uniform vec3 light_direction, light_color, eye_position;
uniform float light_intensity;
uniform int light_enabled, displaced;
uniform int mesh;
void main() {
    vec4 c=texture(material,uv);
    float checker=mod(floor(uv.x*16.0)+floor(uv.y*16.0),2.0);
    vec3 base=mix(vec3(0.085),vec3(0.19),checker);
    vec3 rgb=mix(base, c.rgb, c.a);
    if(mesh==2) { color=vec4(rgb,1); return; }
    vec3 N=normalize(n);
    vec3 geometric=normalize(cross(dFdx(world_position),dFdy(world_position)));
    if(dot(geometric,N)<0.0) geometric=-geometric;
    if(displaced!=0) N=geometric;
    if(has_normal!=0) {
        // Height-derived normal maps already include the displacement slope.
        N=normalize(n);
        vec3 dp1=dFdx(world_position), dp2=dFdy(world_position);
        vec2 duv1=dFdx(uv), duv2=dFdy(uv);
        float determinant=duv1.x*duv2.y-duv1.y*duv2.x;
        if(abs(determinant)>1e-8) {
            vec3 T=(dp1*duv2.y-dp2*duv1.y)/determinant;
            T=normalize(T-N*dot(T,N));
            vec3 B=normalize(cross(N,T))*sign(determinant);
            N=normalize(mat3(T,B,N)*(texture(normal_tex,uv).xyz*2.0-1.0));
        }
    }
    float ao=has_ao!=0 ? texture(ao_tex,uv).r : 1.0;
    vec3 result=rgb*0.35*ao;
    if(light_enabled!=0) {
        vec3 L=normalize(light_direction);
        float ndl=max(dot(N,L),0.0);
        result+=rgb*light_color*ndl*0.65*light_intensity;
        if(has_roughness!=0 && ndl>0.0) {
            float roughness=clamp(texture(roughness_tex,uv).r,0.08,1.0);
            vec3 H=normalize(L+normalize(eye_position-world_position));
            result+=light_color*0.04*pow(max(dot(N,H),0.0),mix(128.0,2.0,roughness))*light_intensity;
        }
    }
    if(has_emission!=0) result+=texture(emission_tex,uv).rgb;
    color=vec4(result,1);
}
