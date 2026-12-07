#version 330 core
in vec2 uv;
out vec4 color;
uniform int op, mode, has_mask;
uniform vec4 p, q;
uniform sampler2D a, b, mask_tex, opacity_tex, emission_tex;
uniform int channels;
uniform vec4 surface[12];

vec3 normal_or(vec3 value, vec3 fallback) {
    return dot(value,value)>0.000001 ? normalize(value) : fallback;
}

vec2 half_tangent(vec3 n, vec3 h, vec3 preferred) {
    vec3 axis=abs(n.x)<0.99 ? vec3(1,0,0) : vec3(0,1,0);
    vec3 fallback=normalize(axis-n*dot(axis,n));
    vec3 t=normal_or(preferred-n*dot(preferred,n),fallback);
    return vec2(dot(h,t),dot(h,cross(n,t)));
}

uint hash(uvec2 v) {
    uint h = v.x * 1597334677u ^ v.y * 3812015801u ^ uint(p.y) * 2798796415u;
    h = (h ^ (h >> 16u)) * 2246822519u;
    return h ^ (h >> 13u);
}
float random_at(vec2 cell) {
    return float(hash(uvec2(ivec2(cell))) & 0xffffffu) / 16777216.0;
}
vec2 gradient(vec2 cell) {
    float angle = random_at(cell) * 6.2831853;
    return vec2(cos(angle), sin(angle));
}
float simplex_corner(vec2 cell, vec2 offset) {
    float t = max(0.5 - dot(offset, offset), 0.0);
    return t*t*t*t * dot(gradient(cell), offset);
}
float normal_sample(vec2 cell) {
    float radius=sqrt(-2.0*log(max(random_at(cell),0.000001)));
    return radius*cos(6.2831853*random_at(cell+vec2(173,131)));
}
float periodic_noise(vec2 point, float period, int basis) {
    vec2 cell=floor(point), f=fract(point);
    vec2 x=vec2(1,0), y=vec2(0,1);
    vec2 c0=mod(cell,period), c1=mod(cell+x,period);
    vec2 c2=mod(cell+y,period), c3=mod(cell+1.0,period);
    vec2 w=f*f*f*(f*(f*6.0-15.0)+10.0);
    vec4 v;
    if (basis==0) v=vec4(random_at(c0),random_at(c1),random_at(c2),random_at(c3));
    else if (basis==1) {
        v=vec4(dot(gradient(c0),f),dot(gradient(c1),f-x),dot(gradient(c2),f-y),dot(gradient(c3),f-1.0));
    } else v=vec4(normal_sample(c0),normal_sample(c1),normal_sample(c2),normal_sample(c3));
    return mix(mix(v.x,v.y,w.x),mix(v.z,v.w,w.x),w.y);
}
float noise_at(vec2 point) {
    vec2 cell = floor(point), f = fract(point);
    if (mode < 2) {
        vec2 w = f*f*f*(f*(f*6.0-15.0)+10.0);
        vec2 x = vec2(1,0), y = vec2(0,1);
        if (mode == 0)
            return mix(mix(random_at(cell),random_at(cell+x),w.x),
                       mix(random_at(cell+y),random_at(cell+1.0),w.x), w.y);
        return 0.5 + 0.65*mix(mix(dot(gradient(cell),f),dot(gradient(cell+x),f-x),w.x),
                            mix(dot(gradient(cell+y),f-y),dot(gradient(cell+1.0),f-1.0),w.x),w.y);
    }
    if (mode == 2) {
        cell = floor(point + (point.x+point.y)*0.3660254);
        f = point - cell + (cell.x+cell.y)*0.21132487;
        vec2 step_xy = f.x > f.y ? vec2(1,0) : vec2(0,1);
        return clamp(0.5 + 35.0*(simplex_corner(cell,f)
            + simplex_corner(cell+step_xy,f-step_xy+0.21132487)
            + simplex_corner(cell+1.0,f-0.57735027)),0.0,1.0);
    }
    float f1 = 99.0, f2 = 99.0;
    for (int y=-2; y<=2; ++y) for (int x=-2; x<=2; ++x) {
        vec2 delta = vec2(x,y);
        vec2 c = cell+delta;
        vec2 feature = vec2(random_at(c), random_at(c+vec2(99,313)));
        float d = length(delta+feature-f);
        if (d < f1) { f2=f1; f1=d; }
        else f2=min(f2,d);
    }
    return clamp(mode==3 ? f1 : (mode==4 ? f2*0.7 : (f2-f1)*2.0), 0.0, 1.0);
}

vec3 srgb(vec3 c) {
    return mix(c*12.92, 1.055*pow(max(c,vec3(0)),vec3(1.0/2.4))-0.055, greaterThan(c,vec3(0.0031308)));
}
vec3 linear_rgb(vec3 c) {
    return mix(c/12.92, pow(max((c+0.055)/1.055,vec3(0)),vec3(2.4)),greaterThan(c,vec3(0.04045)));
}
vec3 oklab(vec3 c) {
    vec3 lms = mat3(0.41222147,0.21190350,0.08830246, 0.53633254,0.68069955,0.28171884, 0.05144599,0.10739696,0.62997870)*c;
    lms = sign(lms)*pow(abs(lms),vec3(1.0/3.0));
    return mat3(0.21045426,1.97799850,0.02590404, 0.79361779,-2.42859221,0.78277177, -0.00407205,0.45059371,-0.80867577)*lms;
}
vec3 from_oklab(vec3 c) {
    vec3 v = mat3(1,1,1, 0.39633778,-0.10556135,-0.08948418, 0.21580376,-0.06385417,-1.29148555)*c;
    return mat3(4.07674166,-1.26843800,-0.00419609, -3.30771159,2.60975740,-0.70341861, 0.23096993,-0.34131940,1.70761470)*(v*v*v);
}
vec3 hsv(vec3 c) {
    float v=max(c.r,max(c.g,c.b)), d=v-min(c.r,min(c.g,c.b));
    float h=0.0;
    if (d>0.00001) {
        h = v==c.r ? (c.g-c.b)/d : (v==c.g ? 2.0+(c.b-c.r)/d : 4.0+(c.r-c.g)/d);
    }
    return vec3(fract(h/6.0),v>0.0 ? d/v : 0.0,v);
}
vec3 from_hsv(vec3 c) {
    return c.z*mix(vec3(1),clamp(abs(fract(c.x+vec3(0,2.0/3.0,1.0/3.0))*6.0-3.0)-1.0,0.0,1.0),c.y);
}
float luminance(vec3 c) { return dot(c,vec3(0.2126,0.7152,0.0722)); }
vec3 with_luminance(vec3 rgb, float target) {
    float initial=luminance(rgb);
    vec3 delta=rgb-initial;
    float minimum=min(delta.r,min(delta.g,delta.b)), maximum=max(delta.r,max(delta.g,delta.b));
    float fit=min(1.0,min(target/max(-minimum,1e-6),(1.0-target)/max(maximum,1e-6)));
    return target+fit*delta;
}
vec3 blend_rgb(vec3 a_rgb, vec3 b_rgb) {
    if (mode==1) return a_rgb*b_rgb;
    if (mode==2) return 1.0-(1.0-a_rgb)*(1.0-b_rgb);
    if (mode==3) return a_rgb+b_rgb;
    if (mode==4) return mix(2.0*a_rgb*b_rgb,1.0-2.0*(1.0-a_rgb)*(1.0-b_rgb),greaterThan(a_rgb,vec3(0.5)));
    if (mode==5) return max(a_rgb-b_rgb,vec3(0));
    if (mode==6) return min(a_rgb,b_rgb);
    if (mode==7) return max(a_rgb,b_rgb);
    if (mode==12) return with_luminance(clamp(b_rgb,0.0,1.0),clamp(luminance(a_rgb),0.0,1.0));
    if (mode==13) return with_luminance(clamp(a_rgb,0.0,1.0),clamp(luminance(b_rgb),0.0,1.0));
    if (mode>=8 && mode<=11) {
        vec3 x=clamp(a_rgb,0.0,1.0), y=clamp(b_rgb,0.0,1.0);
        if (mode==8) {
            vec3 burn=1.0-clamp((1.0-x)/max(y,vec3(0.000001)),0.0,1.0);
            return mix(burn,vec3(1),greaterThanEqual(x,vec3(1)));
        }
        if (mode==9) {
            vec3 dodge=clamp(x/max(1.0-y,vec3(0.000001)),0.0,1.0);
            return mix(dodge,vec3(0),lessThanEqual(x,vec3(0)));
        }
        if (mode==10) return abs(x-y);
        return max(x+y-1.0,vec3(0));
    }
    return b_rgb;
}
float scalar_sample(sampler2D tex) {
    vec4 s=texture(tex,uv);
    return clamp(luminance(s.rgb)*s.a,0.0,1.0);
}
vec3 tangent_map(sampler2D tex) {
    vec4 s=texture(tex,uv);
    return normal_or(mix(vec3(0,0,1),s.rgb*2.0-1.0,s.a),vec3(0,0,1));
}
vec3 reorient_normal(vec3 base, vec3 detail) {
    vec3 t=base+vec3(0,0,1), u=detail*vec3(-1,-1,1);
    // A base exactly at -Z has no unique shortest-arc rotation.
    return t.z>0.000001 ? normal_or(t*(dot(t,u)/t.z)-u,base) : detail*vec3(1,-1,-1);
}
float covered_luminance(vec2 point) {
    vec4 src=texture(a,point);
    return luminance(src.rgb)*src.a;
}
vec2 sobel(vec2 t) {
    vec2 x=vec2(t.x,0), y=vec2(0,t.y);
    float bl=covered_luminance(uv-x-y), br=covered_luminance(uv+x-y);
    float tl=covered_luminance(uv-x+y), tr=covered_luminance(uv+x+y);
    return vec2(
        (br+2.0*covered_luminance(uv+x)+tr)-(bl+2.0*covered_luminance(uv-x)+tl),
        (tl+2.0*covered_luminance(uv+y)+tr)-(bl+2.0*covered_luminance(uv-y)+br));
}
float shape_distance(vec2 pos, vec2 extent) {
    if (mode==1) {
        float r=min(q.x,min(extent.x,extent.y));
        vec2 d=abs(pos)-extent+r;
        return length(max(d,0.0))+min(max(d.x,d.y),0.0)-r;
    }
    if (mode==5) {
        vec2 p=abs(pos);
        float r=min(extent.x,extent.y);
        return length(max(p-max(extent-r,0.0),0.0))-r;
    }
    vec2 p=pos/extent;
    float unit=min(extent.x,extent.y);
    if (mode==0) return (length(p)-1.0)*unit;
    if (mode==2) {
        float sector=6.28318530718/clamp(floor(q.z+0.5),3.0,32.0);
        float a=atan(p.y,p.x+0.000001);
        return (length(p)*cos(round(a/sector)*sector-a)-cos(0.5*sector))*unit;
    }
    if (mode==3) {
        vec2 h=vec2(abs(p.x)*0.63,p.y*0.58+0.37);
        if (h.y+h.x>1.0) return (length(h-vec2(0.25,0.75))-0.35355339)*unit;
        vec2 a=h-vec2(0.0,1.0);
        vec2 b=h-0.5*max(h.x+h.y,0.0);
        return sqrt(min(dot(a,a),dot(b,b)))*sign(h.x-h.y)*unit;
    }
    return (abs(p.x)+abs(p.y)-1.0)*unit*0.70710678;
}
vec3 rgb_hsl(vec3 rgb) {
    float lo=min(rgb.r,min(rgb.g,rgb.b)), hi=max(rgb.r,max(rgb.g,rgb.b));
    float chroma=hi-lo, lightness=(hi+lo)*0.5;
    if (chroma<=0.000001) return vec3(0,0,lightness);
    float hue=hi==rgb.r ? (rgb.g-rgb.b)/chroma
        : (hi==rgb.g ? 2.0+(rgb.b-rgb.r)/chroma : 4.0+(rgb.r-rgb.g)/chroma);
    return vec3(fract(hue/6.0),chroma/max(0.000001,1.0-abs(2.0*lightness-1.0)),lightness);
}
vec3 hsl_rgb(vec3 hsl) {
    vec3 hue=clamp(abs(fract(hsl.x+vec3(0,2.0/3.0,1.0/3.0))*6.0-3.0)-1.0,0.0,1.0);
    float chroma=(1.0-abs(2.0*hsl.z-1.0))*hsl.y;
    return vec3(hsl.z)+chroma*(hue-0.5);
}
vec4 tonal_adjust() {
    vec4 src=texture(a,uv);
    if (mode==0) {
        float low=q.y>0.5 ? scalar_sample(b) : p.x;
        float high=q.z>0.5 ? scalar_sample(mask_tex) : p.y;
        float span=high-low;
        vec3 t=abs(span)<0.000001 ? step(vec3(low),src.rgb) : clamp((src.rgb-low)/span,0.0,1.0);
        return vec4(mix(vec3(p.w),vec3(q.x),pow(t,vec3(1.0/p.z))),src.a);
    }
    if (mode==1 || mode==2) {
        vec3 hsl=rgb_hsl(clamp(src.rgb,0.0,1.0));
        if (mode==1) {
            hsl.x+=p.x;
            hsl.y=clamp(hsl.y*p.y,0.0,1.0);
            hsl.z=clamp(hsl.z+p.z,0.0,1.0);
        } else {
            vec3 from=rgb_hsl(p.rgb), to=rgb_hsl(q.rgb);
            if (from.y<=0.000001 || to.y<=0.000001) return src;
            hsl.x+=to.x-from.x;
        }
        return vec4(hsl_rgb(hsl),src.a);
    }
    float lum=clamp(dot(src.rgb,vec3(0.2126,0.7152,0.0722)),0.0,1.0);
    float result=lum;
    if (mode==3) result=lum*p.y+(1.0-p.y)*p.x;
    else if (mode==4) {
        float pos=q.x>0.5 ? scalar_sample(b) : p.x;
        float contrast=q.y>0.5 ? scalar_sample(mask_tex) : p.y;
        float width=1.0-contrast;
        float lower=1.0-pos*(1.0+width);
        if (pos<=0.0) result=0.0;
        else if (pos>=1.0) result=1.0;
        else result=width<0.000001 ? step(lower,lum) : clamp((lum-lower)/width,0.0,1.0);
        if (p.z>0.5) result=1.0-result;
    } else if (mode==5) {
        float distance=abs(lum-p.x), outer=p.y*0.5;
        float feather=outer*(1.0-p.z);
        result=feather<0.000001 ? float(distance<=outer)
            : 1.0-smoothstep(outer-feather,outer,distance);
    } else if (p.x>0.0 && p.x<1.0) result=fract(lum+p.x);
    return vec4(vec3(result),src.a);
}
float map_at(sampler2D tex, vec2 point) {
    vec4 s=texture(tex,point);
    return clamp(luminance(s.rgb)*s.a,0.0,1.0);
}
vec2 gradient_at(sampler2D tex, vec2 point, float radius) {
    vec2 texel=radius/vec2(textureSize(tex,0));
    vec2 dx=vec2(texel.x,0), dy=vec2(0,texel.y);
    return vec2(map_at(tex,point+dx)-map_at(tex,point-dx),
        map_at(tex,point+dy)-map_at(tex,point-dy))/(2.0*radius);
}
vec2 normal_xy(vec2 point) {
    vec4 s=texture(a,point);
    return (s.xy*2.0-1.0)*s.a*vec2(1.0,p.z>0.5 ? -1.0 : 1.0);
}
vec4 emboss_curvature() {
    if (mode==2) {
        vec4 base=texture(a,uv);
        vec2 slope=has_mask!=0 ? gradient_at(b,uv,p.x) : gradient_at(a,uv,p.x);
        vec3 n=normalize(vec3(-slope*p.y,1));
        vec3 light=vec3(vec2(cos(p.z),sin(p.z))*cos(p.w),sin(p.w));
        vec3 half_dir=normalize(light+vec3(0,0,1));
        float diffuse=max(dot(n,light),0.0);
        float shadow_weight=clamp((light.z-diffuse)/light.z,0.0,1.0);
        float highlight_weight=clamp((diffuse-light.z)/(1.0-light.z),0.0,1.0);
        float shininess=mix(8.0,96.0,q.w);
        float specular=max(0.0,pow(max(dot(n,half_dir),0.0),shininess)-pow(half_dir.z,shininess))*q.w;
        vec3 shaded=mix(base.rgb,base.rgb*surface[0].rgb,shadow_weight);
        shaded=mix(shaded,q.rgb,highlight_weight*0.55)+q.rgb*specular;
        return vec4(clamp(shaded,0.0,1.0),base.a);
    }
    vec2 texel=p.x/vec2(textureSize(a,0));
    vec2 dx=vec2(texel.x,0), dy=vec2(0,texel.y);
    float divergence=normal_xy(uv+dx).x-normal_xy(uv-dx).x+
        normal_xy(uv+dy).y-normal_xy(uv-dy).y;
    if (mode==1) {
        vec2 pp=normal_xy(uv+dx+dy), pm=normal_xy(uv+dx-dy);
        vec2 mp=normal_xy(uv-dx+dy), mm=normal_xy(uv-dx-dy);
        divergence=(2.0*divergence+pp.x+pm.x-mp.x-mm.x+pp.y+mp.y-pm.y-mm.y)*0.25;
    }
    return vec4(vec3(clamp(0.5+p.y*divergence*0.5,0.0,1.0)),1);
}
vec4 premultiplied(vec4 s) { return vec4(s.rgb*s.a,s.a); }
vec4 straight_average(vec4 sum, float total) {
    return vec4(sum.a>0.0 ? sum.rgb/sum.a : vec3(0),sum.a/total);
}
bool prefer_tap(vec4 current, vec4 candidate) {
    float a_luma=luminance(current.rgb)*current.a, b_luma=luminance(candidate.rgb)*candidate.a;
    return mode==1 ? b_luma<a_luma : b_luma>a_luma;
}
vec4 slope_blur() {
    vec4 base=texture(a,uv);
    if (p.x<=0.0) return base;
    vec2 point=uv;
    vec2 size=vec2(textureSize(a,0)), map_size=vec2(textureSize(b,0));
    vec4 result=base, sum=premultiplied(base);
    for (int i=0;i<int(p.y);++i) {
        vec2 slope=gradient_at(b,point,1.0)*map_size;
        if (i==0 && dot(slope,slope)<0.00000001) return base;
        point-=slope/max(1.0,length(slope))*p.x/(p.y*size);
        vec4 tap=texture(a,point);
        if (mode==0) sum+=premultiplied(tap);
        else if (prefer_tap(result,tap)) result=tap;
    }
    return mode==0 ? straight_average(sum,p.y+1.0) : result;
}
vec4 mapped_blur() {
    float radius=p.x*(mode==0 ? map_at(b,uv) : 1.0);
    vec4 base=texture(a,uv);
    if (radius<0.001) return base;
    vec2 size=vec2(textureSize(a,0));
    vec2 axis=vec2(cos(p.y),sin(p.y)), across=vec2(-axis.y,axis.x)*(1.0-p.z);
    vec4 sum=premultiplied(base);
    for (int i=0;i<int(q.x);++i) {
        float r=sqrt((float(i)+0.5)/q.x);
        for (int j=0;j<int(q.y);++j) {
            float angle=6.283185307*(float(j)+fract(float(i)*0.618033989))/q.y;
            vec2 offset=(axis*(r*cos(angle)+p.w)+across*(r*sin(angle)))*radius/size;
            sum+=premultiplied(texture(a,uv+offset));
        }
    }
    return straight_average(sum,1.0+q.x*q.y);
}
vec2 warp_vector(vec2 point) {
    float angle=p.y+p.z*map_at(mask_tex,point);
    return vec2(cos(angle),sin(angle))*p.x*(q.y>0.5 ? map_at(b,point) : 1.0);
}
vec4 directional_warp() {
    vec2 point=uv+warp_vector(uv);
    vec4 first=texture(a,point);
    if (p.w<=0.0 || p.x==0.0) return first;
    vec4 result=first, sum=premultiplied(first);
    float total=1.0;
    for (int i=1;i<=8;++i) {
        point+=warp_vector(point)*p.w/8.0;
        float weight=1.0-q.x*float(i)/8.0;
        vec4 tap=texture(a,point);
        if (mode==0) {
            sum+=weight*premultiplied(tap);
            total+=weight;
        } else {
            tap=mix(first,tap,weight);
            if (prefer_tap(result,tap)) result=tap;
        }
    }
    return mode==0 ? straight_average(sum,total) : result;
}
vec4 texture_extrema() {
    if (mode<=1) {
        ivec2 point=ivec2(gl_FragCoord.xy)*2, limit=textureSize(a,0);
        bool raw=p.x>0.5;
        vec2 result=raw ? vec2(65504,-65504) : vec2(1,0);
        for (int y=0;y<2;++y) for (int x=0;x<2;++x) {
            ivec2 tap=point+ivec2(x,y);
            if (any(greaterThanEqual(tap,limit))) continue;
            vec4 value=texelFetch(a,tap,0);
            vec2 interval=value.rg;
            if (mode==0) {
                if (!raw && value.a<=0.0) continue;
                interval=vec2(raw ? value.r : clamp(luminance(value.rgb),0.0,1.0));
            }
            result=vec2(min(result.x,interval.x),max(result.y,interval.y));
        }
        return vec4(result,0,1);
    }
    vec2 interval=texelFetch(b,ivec2(0),0).rg;
    if (mode<=3) {
        float endpoint=interval.x>interval.y ? 0.0 : (mode==2 ? interval.x : interval.y);
        return vec4(vec3(endpoint),1);
    }
    vec4 src=texture(a,uv);
    float span=interval.y-interval.x;
    if (span<=0.000001 || src.a<=0.0) return src;
    return vec4(vec3(clamp((luminance(src.rgb)-interval.x)/span,0.0,1.0)),src.a);
}
float distance_sq(vec2 seed, vec2 at) {
    if (seed.x<0.0) return 1e10;
    vec2 d=seed-at;
    return dot(d,d);
}
float signed_distance_at(ivec2 at) {
    vec4 seeds=texelFetch(a,clamp(at,ivec2(0),textureSize(a,0)-1),0);
    vec2 point=vec2(clamp(at,ivec2(0),textureSize(a,0)-1));
    bool inside=all(equal(seeds.xy,point));
    float dist=sqrt(distance_sq(inside ? seeds.zw : seeds.xy,point))-0.5;
    return inside ? dist : -dist;
}
float bevel_height(ivec2 at) {
    float sd=signed_distance_at(at);
    if (abs(p.x)<0.000001) return step(0.0,sd);
    float height=p.x>0.0 ? sd/p.x : 1.0-sd/p.x;
    height=clamp(height,0.0,1.0);
    if (has_mask!=0) {
        float width=float(textureSize(b,0).x);
        return map_at(b,vec2((height*(width-1.0)+0.5)/width,0.5));
    }
    return p.z>0.5 ? smoothstep(0.0,1.0,height) : height;
}
vec4 mask_distance_field() {
    ivec2 at=ivec2(gl_FragCoord.xy);
    vec2 point=vec2(at), missing=vec2(-1);
    if (mode==0) {
        float coverage=p.y>0.5 ? texture(a,uv).a : map_at(a,uv);
        return coverage>=p.x ? vec4(point,missing) : vec4(missing,point);
    }
    if (mode==1) {
        vec4 nearest=texelFetch(a,at,0);
        vec2 best=vec2(distance_sq(nearest.xy,point),distance_sq(nearest.zw,point));
        ivec2 limit=textureSize(a,0);
        for (int y=-1;y<=1;++y) for (int x=-1;x<=1;++x) {
            if (x==0 && y==0) continue;
            ivec2 tap=at+ivec2(x,y)*int(p.x);
            if (any(lessThan(tap,ivec2(0))) || any(greaterThanEqual(tap,limit))) continue;
            vec4 candidate=texelFetch(a,tap,0);
            float da=distance_sq(candidate.xy,point), db=distance_sq(candidate.zw,point);
            if (da<best.x) { nearest.xy=candidate.xy; best.x=da; }
            if (db<best.y) { nearest.zw=candidate.zw; best.y=db; }
        }
        return nearest;
    }
    if (mode==2) return vec4(vec3(clamp(0.5+signed_distance_at(at)/(2.0*p.x),0.0,1.0)),1);
    if (mode==3) return vec4(vec3(bevel_height(at)),1);
    ivec2 dx=ivec2(1,0), dy=ivec2(0,1);
    vec2 gradient=vec2(bevel_height(at+dx)-bevel_height(at-dx),bevel_height(at+dy)-bevel_height(at-dy))*0.5;
    vec3 n=normalize(vec3(-p.y*gradient*vec2(1.0,p.w>0.5 ? -1.0 : 1.0),1.0));
    return vec4(0.5+n*0.5,1);
}
vec2 rotate_to_axis(vec2 point, float angle) {
    vec2 axis=vec2(cos(angle),sin(angle));
    return vec2(dot(point,axis),dot(point,vec2(-axis.y,axis.x)));
}
vec2 cell_random(vec2 cell) {
    return vec2(random_at(cell),random_at(cell+vec2(127,353)));
}
vec4 tile_stamp(vec2 local, vec2 extent, float aa) {
    vec2 coord=local/extent;
    float d=mode==1 ? (length(coord)-0.5)*min(extent.x,extent.y)
        : max(abs(local.x)-0.5*extent.x,abs(local.y)-0.5*extent.y);
    float coverage=1.0-smoothstep(-aa,aa,d);
    vec4 stamp=mode==2 ? texture(a,clamp(coord+0.5,0.0,1.0)) : vec4(1);
    return vec4(stamp.rgb,stamp.a*coverage);
}
vec3 tiled_pattern() {
    vec2 period=vec2(p.x,p.z), point=uv*period, cell=floor(point);
    float aa=max(0.5*max(fwidth(point.x),fwidth(point.y)),0.000001);
    vec4 best=vec4(0);
    for (int y=-1;y<=1;++y) for (int x=-1;x<=1;++x) {
        vec2 source=cell+vec2(x,y), key=mod(source,period);
        if (random_at(key+vec2(89,11))<q.z) continue;
        vec2 center=source+0.5+q.x*(cell_random(key)-0.5);
        float angle=(2.0*random_at(key+vec2(31,67))-1.0)*q.y;
        vec2 point_in_stamp=rotate_to_axis(point-center,angle);
        if (random_at(key+vec2(59,293))<q.w) {
            bool horizontal=random_at(key+vec2(17,57))<0.5;
            float cut=mix(0.3,0.7,random_at(key+vec2(77,91)));
            vec2 cell_sizes=vec2(cut,1.0-cut);
            for (int i=0;i<2;++i) {
                float shift=0.5*(i==0 ? -cell_sizes.y : cell_sizes.x);
                vec2 offset=horizontal ? vec2(shift,0) : vec2(0,shift);
                vec2 extent=horizontal ? vec2(cell_sizes[i],1) : vec2(1,cell_sizes[i]);
                vec4 stamp=tile_stamp(point_in_stamp-offset,extent*p.w,aa);
                if (stamp.a>best.a) best=stamp;
            }
        } else {
            vec4 stamp=tile_stamp(point_in_stamp,vec2(p.w),aa);
            if (stamp.a>best.a) best=stamp;
        }
    }
    return best.rgb*best.a;
}
float scratch_field() {
    vec2 point=uv*p.x, cell=floor(point);
    float aa=max(0.5*max(fwidth(point.x),fwidth(point.y)),0.000001);
    float value=0.0;
    for (int y=-1;y<=1;++y) for (int x=-1;x<=1;++x) {
        vec2 source=cell+vec2(x,y), key=mod(source,p.x);
        if (random_at(key+vec2(133,19))>=q.w) continue;
        vec2 center=source+0.5+0.64*(cell_random(key)-0.5);
        float angle=q.x+q.y*(2.0*random_at(key+vec2(91,73))-1.0);
        vec2 local=rotate_to_axis(point-center,angle);
        vec2 properties=cell_random(key+vec2(43,139));
        float half_length=p.z*mix(0.24,0.5,properties.x);
        float nearest_x=clamp(local.x,-half_length,half_length);
        float t=nearest_x/half_length;
        float bend=q.z*(2.0*properties.y-1.0)*t*t;
        float d=length(local-vec2(nearest_x,bend));
        float width=0.5*p.w*mix(0.4,1.0,random_at(key+vec2(5,121)));
        value=max(value,1.0-smoothstep(max(width-aa,0.0),width+aa,d));
    }
    return value;
}
float starburst_field() {
    const float tau=6.283185307;
    vec2 point=fract(uv*q.w)-0.5;
    float r=length(point);
    float phase=(atan(point.y,point.x+0.000001)-q.x)*p.x/tau;
    float center=floor(phase+0.5), value=0.0;
    float footprint=max(fwidth(point.x),fwidth(point.y));
    float aa=max(footprint*p.x/(tau*max(r,footprint)),0.000001);
    for (int i=-1;i<=1;++i) {
        float id=center+float(i), key=mod(id,p.x);
        vec2 random=cell_random(vec2(key,0));
        float extent=p.z*mix(1.0,mix(0.32,1.0,random.x),q.z);
        float taper=clamp(1.0-r/extent,0.0,1.0);
        float distance=abs(phase-id-q.y*(random.y-0.5));
        float ray=1.0-smoothstep(max(p.w*taper-aa,0.0),p.w*taper+aa,distance);
        value=max(value,ray*taper);
    }
    return mix(1.0,value,smoothstep(0.0,min(p.z,2.0*footprint),r));
}
float crystal_field() {
    vec2 point=uv*p.x, cell=floor(point);
    float f1=99.0, f2=99.0;
    for (int y=-2;y<=2;++y) for (int x=-2;x<=2;++x) {
        vec2 neighbor=cell+vec2(x,y);
        vec2 center=neighbor+0.5+p.z*(cell_random(mod(neighbor,p.x))-0.5);
        vec2 d=abs(rotate_to_axis(center-point,0.38));
        float distance=max(d.x,d.y)+0.62*min(d.x,d.y);
        if (distance<f1) { f2=f1; f1=distance; }
        else f2=min(f2,distance);
    }
    return p.w>0.5 ? 1.0-smoothstep(0.0,0.19,f2-f1) : clamp(f1,0.0,1.0);
}
vec4 mapped_shape() {
    const float tau=6.283185307;
    vec2 point=uv-0.5;
    float turn=fract((atan(point.y,point.x+0.000001)-q.x)/tau);
    float along=turn, d=length(point)-p.z;
    if (q.y>0.5) {
        float sector=turn*p.x, half_angle=0.5*tau/p.x;
        float a=(2.0*fract(sector)-1.0)*half_angle;
        along=(floor(sector)+0.5+0.5*tan(a)/tan(half_angle))/p.x;
        d=length(point)*cos(a)-p.z*cos(half_angle);
    }
    float across=d/p.w+0.5;
    if (across<0.0 || across>1.0) return vec4(0);
    return texture(a,vec2(fract(along*p.y),across));
}
uint volume_hash(ivec3 cell) {
    uvec3 s=uvec3(cell);
    uint h=(s.x*1597334677u)^(s.y*3812015801u)^(s.z*1811187113u)^(uint(p.y)*2798796415u);
    h=(h^(h>>16u))*2246822519u;
    return h^(h>>13u);
}
float corner3(ivec3 cell, vec3 delta) {
    uint h=volume_hash(cell);
    int zero=int((h>>3u)%3u);
    float first=(h&1u)==0u ? -1.0 : 1.0;
    float second=(h&2u)==0u ? -1.0 : 1.0;
    return 0.70710678*(first*delta[(zero+1)%3]+second*delta[(zero+2)%3]);
}
float perlin3(vec3 point) {
    ivec3 cell=ivec3(floor(point));
    vec3 f=fract(point), fade=f*f*f*(f*(f*6.0-15.0)+10.0);
    vec2 layers;
    for (int z=0;z<2;++z) {
        vec2 rows;
        for (int y=0;y<2;++y) {
            ivec3 offset=ivec3(0,y,z);
            float left=corner3(cell+offset,f-vec3(offset));
            offset.x=1;
            float right=corner3(cell+offset,f-vec3(offset));
            rows[y]=mix(left,right,fade.x);
        }
        layers[z]=mix(rows.x,rows.y,fade.y);
    }
    return mix(layers.x,layers.y,fade.z);
}
float simplex_corner3(ivec3 cell, vec3 delta) {
    float window=max(0.6-dot(delta,delta),0.0);
    return window*window*window*window*corner3(cell,delta);
}
float simplex3(vec3 point) {
    ivec3 cell=ivec3(floor(point+dot(point,vec3(1.0/3.0))));
    vec3 f=point-vec3(cell)+dot(vec3(cell),vec3(1.0/6.0));
    vec3 rank=vec3(float(f.x>=f.y)+float(f.x>=f.z),
        float(f.y>f.x)+float(f.y>=f.z),float(f.z>f.x)+float(f.z>f.y));
    vec3 first=step(1.5,rank), second=step(0.5,rank);
    return simplex_corner3(cell,f)+simplex_corner3(cell+ivec3(first),f-first+1.0/6.0)
        +simplex_corner3(cell+ivec3(second),f-second+1.0/3.0)+simplex_corner3(cell+1,f-0.5);
}
float distance_metric(vec3 delta, int metric) {
    vec3 d=abs(delta);
    if (metric==1) return d.x+d.y+d.z;
    if (metric==2) return max(d.x,max(d.y,d.z));
    return dot(d,d);
}
float cells3(vec3 point) {
    ivec3 cell=ivec3(floor(point));
    vec3 f=fract(point);
    float f1=99.0, f2=99.0, id=0.0;
    int metric=int(surface[0].w);
    for (int z=-2;z<=2;++z) for (int y=-2;y<=2;++y) for (int x=-2;x<=2;++x) {
        ivec3 offset=ivec3(x,y,z);
        vec3 delta=vec3(offset)+0.5-f;
        if (distance_metric(max(abs(delta)-0.5*q.z,0.0),metric)>=f2) continue;
        uint h=volume_hash(cell+offset);
        vec3 jitter=vec3(uvec3(h,h>>8u,h>>16u)&255u)/255.0-0.5;
        float d=distance_metric(delta+q.z*jitter,metric);
        if (d<f1) { f2=f1; f1=d; id=float(h&65535u)/65535.0; }
        else f2=min(d,f2);
    }
    if (metric==0) { f1=sqrt(f1); f2=sqrt(f2); }
    if (mode==0) return f1;
    if (mode==1) return f2;
    if (mode==2) return f2-f1;
    if (mode==3) return 1.0-smoothstep(0.0,q.w,f2-f1);
    if (mode==5) return f1*f2;
    if (mode==6) return f1/max(f2,0.00001);
    return id;
}
vec4 volume_texture() {
    vec4 position=has_mask!=0 ? texture(a,uv) : vec4(uv,op==46 ? p.w : p.z,1);
    if (position.a<=0.0) return vec4(0);
    float value=0.0;
    if (op==46) {
        vec3 point=position.rgb-p.xyz;
        if (mode==0) {
            vec3 axis=q.xyz-p.xyz;
            float span=dot(axis,axis);
            if (span>0.0) value=clamp((dot(point,axis)/span-0.5)/max(1.0-q.w,0.00001)+0.5,0.0,1.0);
        } else {
            vec3 turns=surface[0].xyz;
            point.xy=rotate_to_axis(point.xy,turns.z);
            point.zx=rotate_to_axis(point.zx,turns.y);
            point.yz=rotate_to_axis(point.yz,turns.x);
            vec3 local=abs(point/q.xyz);
            float d=mode==1 ? length(local)
                : (mode==2 ? max(local.x,max(local.y,local.z)) : max(length(local.xy),local.z));
            value=q.w>0.0 ? clamp((1.0-d)/q.w,0.0,1.0) : float(d<=1.0);
        }
    } else {
        float scale=p.x, weight=1.0, total=0.0;
        vec3 point=position.rgb*surface[0].xyz+surface[1].xyz;
        for (int i=0;i<int(p.w) && weight>0.0;++i) {
            vec3 sample_at=point*scale;
            float n;
            if (op==45) n=cells3(sample_at);
            else if (mode==1) n=0.5+16.0*simplex3(sample_at);
            else {
                n=perlin3(sample_at);
                n=mode==2 ? 1.0-min(2.0*abs(n),1.0) : 0.5+0.75*n;
            }
            value+=weight*clamp(n,0.0,1.0);
            total+=weight;
            scale*=q.y;
            weight*=q.x;
        }
        value/=total;
        if (op==45 && surface[1].w>0.5) value=1.0-value;
    }
    return vec4(vec3(value),position.a);
}
vec4 shape_effect() {
    vec4 original=texture(b,uv);
    vec4 shape=q.z>0.5 ? original : vec4(surface[1].rgb,clamp(luminance(original.rgb)*original.a,0.0,1.0));
    ivec2 at=ivec2(gl_FragCoord.xy);
    bool shadow=mode==2, inner=!shadow && p.w>0.5;
    if (shadow) at-=ivec2(q.xy);
    if (any(lessThan(at,ivec2(0))) || any(greaterThanEqual(at,textureSize(a,0)))) return shape;
    float distance=signed_distance_at(at);
    float d=inner ? distance : -distance;
    if (shadow) d=max(d,0.0);
    if (d<0.0) return shape;
    float effect=mode==0 ? 1.0-smoothstep(max(p.x-0.5,0.0),p.x+0.5,d)
        : 1.0-smoothstep(p.x*min(p.z,0.999),p.x,d);
    effect*=p.y;
    if (effect<=0.0) return shape;
    if (inner) return vec4(mix(shape.rgb,surface[0].rgb,effect),shape.a);
    float behind=effect*(1.0-shape.a), alpha=shape.a+behind;
    vec3 rgb=alpha>0.0 ? (shape.rgb*shape.a+surface[0].rgb*behind)/alpha : vec3(0);
    return vec4(rgb,alpha);
}
vec4 radial_blur() {
    if (q.x<=1.0 || (mode==0 ? p.z<=0.0 : p.w<=0.0)) return texture(a,uv);
    vec2 point=uv-p.xy;
    vec4 sum=vec4(0);
    for (int i=0;i<int(q.x);++i) {
        float f=float(i)/(q.x-1.0)-0.5;
        vec2 pos=mode==0 ? rotate_to_axis(point,p.z*f) : point*(1.0+2.0*p.w*f);
        sum+=premultiplied(texture(a,p.xy+pos));
    }
    return straight_average(sum,q.x);
}
vec4 height_blend() {
    vec4 bottom=texture(a,uv), top=texture(b,uv);
    float lo=luminance(bottom.rgb), hi=luminance(top.rgb);
    float decision=hi-lo+p.x;
    float mix_amount=p.y>0.0 ? smoothstep(-p.y,p.y,decision) : step(0.0,decision);
    float weight=p.z*top.a*(has_mask!=0 ? scalar_sample(mask_tex) : 1.0);
    weight*=bottom.a<=0.0 ? 1.0 : mix_amount;
    if (mode==1) return vec4(vec3(weight),1);
    float kept=bottom.a*(1.0-weight), alpha=kept+weight;
    return vec4(vec3(alpha>0.0 ? (lo*kept+hi*weight)/alpha : 0.0),alpha);
}
vec4 multi_directional_warp() {
    float distance=p.x*(has_mask!=0 ? map_at(b,uv) : 1.0);
    vec4 base=texture(a,uv);
    if (distance<=0.0) return base;
    vec4 sum=vec4(0), best=base;
    for (int i=0;i<int(p.z);++i) {
        float angle=p.y+3.141592654*float(i)/p.z;
        vec2 dx=vec2(cos(angle),sin(angle))*distance;
        vec4 forward=texture(a,uv+dx), back=texture(a,uv-dx);
        if (mode==0) sum+=premultiplied(forward)+premultiplied(back);
        else {
            if (i==0 || prefer_tap(best,forward)) best=forward;
            if (prefer_tap(best,back)) best=back;
        }
    }
    return mode==0 ? straight_average(sum,2.0*p.z) : best;
}
vec4 gradient_map() {
    vec4 src=texture(a,uv);
    float t=clamp(luminance(src.rgb),0.0,1.0);
    vec3 rgb;
    if (has_mask!=0) {
        float width=float(textureSize(b,0).x);
        rgb=texture(b,vec2((t*(width-1.0)+0.5)/width,0.5)).rgb;
    } else {
        bool lower=t<=p.x;
        vec3 left=lower ? surface[0].rgb : surface[1].rgb;
        vec3 right=lower ? surface[1].rgb : surface[2].rgb;
        float local=lower ? t/p.x : (t-p.x)/(1.0-p.x);
        rgb=mode==0 ? mix(left,right,local) : clamp(from_oklab(mix(oklab(left),oklab(right),local)),0.0,1.0);
    }
    return vec4(rgb,src.a);
}
bool earlier_label(vec2 candidate, vec2 current) {
    return candidate.x>=0.0 &&
        (candidate.y<current.y || (candidate.y==current.y && candidate.x<current.x));
}
vec4 flood_labels() {
    ivec2 at=ivec2(gl_FragCoord.xy);
    if (mode==0) {
        float coverage=map_at(a,uv);
        return vec4(coverage>0.0 && coverage>=p.x ? vec2(at) : vec2(-1),0,0);
    }
    vec2 label=texelFetch(a,at,0).rg;
    if (mode==2) {
        if (all(equal(label,texelFetch(b,at,0).rg))) discard;
        return vec4(1);
    }
    if (mode==3) return label.x<0.0 ? vec4(0) : vec4((label+0.5)/vec2(textureSize(a,0)),0,1);
    if (label.x>=0.0) {
        ivec2 limit=textureSize(a,0);
        for (int y=-1;y<=1;++y) for (int x=-1;x<=1;++x) {
            if (x==0 && y==0) continue;
            if (p.x<0.5 && x!=0 && y!=0) continue;
            ivec2 tap=at+ivec2(x,y);
            if (any(lessThan(tap,ivec2(0))) || any(greaterThanEqual(tap,limit))) continue;
            vec2 candidate=texelFetch(a,tap,0).rg;
            if (earlier_label(candidate,label)) label=candidate;
        }
        // Jump down the previous pass's links without crossing a region boundary.
        for (int i=0;i<8;++i) {
            vec2 parent=texelFetch(a,ivec2(label),0).rg;
            if (!earlier_label(parent,label)) break;
            label=parent;
        }
    }
    return vec4(label,0,0);
}
bool decode_region(out vec2 seed) {
    vec4 key=texture(a,uv);
    vec2 size=vec2(textureSize(a,0));
    seed=floor(key.rg*size);
    return key.a>0.0 && all(greaterThanEqual(seed,vec2(0))) && all(lessThan(seed,size));
}
vec4 region_color() {
    vec2 seed;
    if (!decode_region(seed)) return vec4(0);
    vec3 ref=has_mask!=0 ? texture(b,(seed+0.5)/p.x).rgb+vec3(p.z-0.5) : vec3(p.z);
    float g=random_at(seed);
    vec3 random=mode==0 ? vec3(g) : vec3(g,random_at(seed+vec2(17,319)),random_at(seed+vec2(61,77)));
    if (mode==0) ref=vec3(luminance(ref));
    return vec4(clamp(ref+p.w*(2.0*random-1.0),0.0,1.0),1);
}
vec4 region_coordinates() {
    vec2 seed;
    if (!decode_region(seed)) return vec4(0);
    vec4 stats=texelFetch(b,ivec2(seed),0);
    vec2 first=stats.xy, last=-stats.zw;
    vec2 size=last-first+1.0;
    if (any(lessThanEqual(size,vec2(0)))) return vec4(0);
    vec2 local=(gl_FragCoord.xy-first)/size;
    if (mode==0) return vec4(local,0,1);
    if (mode==1) return vec4(vec3(size.x/p.x),1);
    if (mode==2) return vec4(vec3(size.y/p.x),1);
    if (mode==3) return vec4(vec3(max(size.x,size.y)/p.x),1);
    if (mode==4) return vec4((first+last+1.0)/(2.0*p.x),0,1);
    float angle=p.z+p.w*(2.0*random_at(seed)-1.0);
    if (mode==5) {
        vec2 axis=vec2(cos(angle),sin(angle));
        float level=0.5+dot(local-0.5,axis)/(abs(axis.x)+abs(axis.y));
        return vec4(vec3(level),1);
    }
    vec2 pattern=rotate_to_axis(local-0.5,angle)/q.x+0.5;
    if (any(lessThan(pattern,vec2(0))) || any(greaterThan(pattern,vec2(1)))) return vec4(0);
    return texture(mask_tex,pattern);
}
int unpack_count(vec2 digits) {
    return int(digits.x)+256*int(digits.y);
}
vec4 region_index() {
    ivec2 size=textureSize(a,0), at=ivec2(gl_FragCoord.xy);
    if (mode==0) {
        vec2 anchor;
        return vec4(float(decode_region(anchor) && all(equal(ivec2(anchor),at))),0,0,0);
    }
    if (mode==1) {
        int count=unpack_count(texelFetch(a,at,0).rg);
        int earlier=at.y*size.x+at.x-int(p.x);
        if (earlier>=0) count+=unpack_count(texelFetch(a,ivec2(earlier%size.x,earlier/size.x),0).rg);
        // Half floats store both integer digits exactly, even when the total exceeds 2048.
        return vec4(count%256,count/256,0,0);
    }
    vec2 anchor;
    if (!decode_region(anchor)) return vec4(0);
    int rank=unpack_count(texelFetch(b,ivec2(anchor),0).rg)-1;
    if (rank<0) return vec4(0);
    if (mode==3) return vec4(float(rank%256)/255.0,float(rank/256)/255.0,0,1);
    int total=unpack_count(texelFetch(b,size-1,0).rg);
    return vec4(vec3(float(rank)/float(total)),1);
}
vec3 decoded_normal(vec3 color) {
    return normal_or(2.0*color-1.0,vec3(0,0,1));
}
vec4 color_mask() {
    vec4 src=texture(a,uv);
    vec3 ref=has_mask!=0 ? texture(b,uv).rgb : p.rgb;
    float d=length(src.rgb-ref)/sqrt(3.0);
    if (mode==1) d=abs(luminance(src.rgb)-luminance(ref));
    if (mode==2) d=distance(oklab(src.rgb),oklab(ref));
    if (mode==3) d=acos(clamp(dot(decoded_normal(src.rgb),decoded_normal(ref)),-1.0,1.0))/3.14159265;
    float weight=q.y>0.0 ? 1.0-smoothstep(q.x,q.x+q.y,d) : float(d<=q.x);
    return vec4(vec3(src.a*weight),1);
}
vec4 auto_crop() {
    const vec4 empty=vec4(32768);
    if (mode<2) {
        ivec2 start=ivec2(gl_FragCoord.xy)*2;
        vec4 box=empty;
        for (int y=0;y<2;++y) for (int x=0;x<2;++x) {
            ivec2 at=start+ivec2(x,y);
            vec4 tap=texelFetch(a,at,0);
            if (mode==0) {
                float visible=p.y>0.5 ? tap.a : max(tap.r,max(tap.g,tap.b))*tap.a;
                tap=visible>p.x ? vec4(vec2(at),-vec2(at)) : empty;
            }
            box=min(box,tap);
        }
        return box;
    }
    vec4 box=texelFetch(b,ivec2(0),0);
    vec2 first=box.xy, last=-box.zw;
    if (any(lessThan(last,first))) return vec4(0);
    vec2 extent=vec2(textureSize(a,0)), span=last-first+1.0;
    vec2 scale=extent;
    if (mode==3) scale=vec2(max(span.x,span.y));
    if (mode==4) scale=span;
    vec2 at=(uv-0.5)*scale+(first+last+1.0)*0.5;
    if (any(lessThan(at,first)) || any(greaterThanEqual(at,last+1.0))) return vec4(0);
    if (p.x==1.0 || (p.x==0.0 && mode==2)) return texelFetch(a,ivec2(at),0);
    return texture(a,clamp(at,first+0.5,last+0.5)/extent);
}
vec4 sample_repeat_tex(sampler2D tex, vec2 point, bool repeat_y) {
    ivec2 size=textureSize(tex,0);
    vec2 normalized=vec2(fract(point.x),repeat_y ? fract(point.y) :
        clamp(point.y,0.5/float(size.y),1.0-0.5/float(size.y)));
    vec2 pixel=normalized*vec2(size)-0.5;
    ivec2 low=(ivec2(floor(pixel))+size)%size, high=(low+1)%size;
    vec2 f=fract(pixel);
    vec4 lo=mix(texelFetch(tex,low,0),texelFetch(tex,ivec2(high.x,low.y),0),f.x);
    vec4 hi=mix(texelFetch(tex,ivec2(low.x,high.y),0),texelFetch(tex,high,0),f.x);
    return mix(lo,hi,f.y);
}
vec4 sample_repeat(vec2 point, bool repeat_y) {
    return sample_repeat_tex(a,point,repeat_y);
}
vec4 uv_distortion() {
    vec2 point=uv;
    if (mode<2) {
        if (has_mask==0) return texture(a,uv);
        vec2 offset=2.0*texture(b,uv).rg-1.0;
        point+=p.x*offset*vec2(1,p.y);
    } else {
        bool vertical=p.y>0.5;
        float pivot=p.z==0.0 ? 0.5 : float((p.z==1.0)!=vertical);
        if (vertical) point.y-=p.x*(uv.x-pivot);
        else point.x-=p.x*(uv.y-pivot);
        if (mode==2 && (any(lessThan(point,vec2(0))) || any(greaterThan(point,vec2(1)))))
            return vec4(0);
    }
    return (mode==0 || mode==3) ? sample_repeat(point,true) : texture(a,point);
}
vec4 stamp_scatter() {
    vec2 grid=p.xz, point=uv*grid, home=floor(point);
    vec4 acc=vec4(0), descriptor=vec4(0);
    vec4 control=surface[0], inputs=surface[1];
    float aa=length(grid*fwidth(uv));
    // Each rotating stamp has a bounding radius <= 1.5/sqrt(2), plus half a cell of jitter.
    for (int y=-2;y<=2;++y) for (int x=-2;x<=2;++x) {
        vec2 cell=home+vec2(x,y);
        vec2 key=mod(cell,grid);
        vec2 center=cell+0.5+q.x*(cell_random(key)-0.5);
        float size=p.w*(1.0-q.y*random_at(key+vec2(91,43)));
        if (size<1e-4) continue;
        vec2 delta=(point-center)/size;
        if (dot(delta,delta)>0.5) continue;
        vec2 anchor=(key+0.5)/grid;
        float density=control.x*(inputs.z>0.5 ? map_at(mask_tex,anchor) : 1.0);
        if (random_at(key+vec2(37,171))>=density) continue;
        float angle=q.z+q.w*(2.0*random_at(key+vec2(713,125))-1.0);
        vec2 st=rotate_to_axis(delta,angle)+0.5;
        if (any(lessThan(st,vec2(0))) || any(greaterThan(st,vec2(1)))) continue;
        bool use_b=inputs.y>0.5 && random_at(key+vec2(19,567))<control.y;
        vec4 stamp;
        if (use_b) stamp=textureLod(b,st,0.0);
        else if (inputs.x>0.5) stamp=textureLod(a,st,0.0);
        else {
            float feather=clamp(aa/size,0.0001,0.49);
            stamp=vec4(vec3(1),1.0-smoothstep(0.5-feather,0.5,length(delta)));
        }
        if (control.w>0.5) stamp=vec4(vec3(1),luminance(stamp.rgb)*stamp.a);
        if (stamp.a<=0.0) continue;
        if (mode==0) {
            stamp.rgb*=1.0-control.z*random_at(key+vec2(103,211));
            acc=vec4(stamp.rgb*stamp.a,stamp.a)+acc*(1.0-stamp.a);
        } else {
            descriptor=vec4(mode==1 ? anchor : st,float(use_b),stamp.a);
        }
    }
    if (mode!=0) return descriptor;
    return straight_average(acc,1.0);
}
vec4 scatter_mask() {
    vec4 key=texture(a,uv);
    bool match_pattern=p.z<0.5 || abs(key.b-(p.z-1.0))<0.5;
    bool keep=key.a>0.0 && match_pattern && random_at(floor(key.rg*256.0))<p.x;
    float value=keep ? (mode==0 ? key.a : 1.0) : 0.0;
    return vec4(vec3(value),1);
}
vec4 hdr_viewer() {
    vec4 src=texture(a,uv);
    float low=min(src.r,min(src.g,src.b)), high=max(src.r,max(src.g,src.b));
    float gray=0.8*clamp(luminance(src.rgb),0.0,1.0);
    float below=low<0.0 ? 0.35+0.65*clamp(low/min(p.x,-1e-6),0.0,1.0) : 0.0;
    float above=high>1.0 ? 0.35+0.65*clamp((high-1.0)/max(p.y-1.0,1e-6),0.0,1.0) : 0.0;
    vec3 result=vec3(gray);
    if (below>0.0 && above>0.0) result=vec3(1,0,1)*max(below,above);
    else if (below>0.0) result=vec3(0,0.85,1)*below;
    else if (above>0.0) result=vec3(1,0.42,0)*above;
    return vec4(result,src.a);
}
float slice_height(float u) {
    vec2 at=q.y>0.5 ? vec2(p.x,u) : vec2(u,p.x);
    return p.y*luminance(texture(a,at).rgb)+p.z;
}
vec4 cross_section() {
    float height;
    if (p.w>0.0) {
        float segment=uv.x*p.w;
        float base=floor(segment)/p.w;
        height=mix(slice_height(base),slice_height(base+1.0/p.w),fract(segment));
    } else {
        height=slice_height(uv.x);
    }
    float y=mode==3 ? abs(2.0*uv.y-1.0) : uv.y;
    float aa=max(0.5*fwidth(uv.y),1e-6);
    float value=1.0-smoothstep(-aa,aa,y-height);
    if (mode==1) {
        float slope=dFdx(height)/max(dFdx(uv.x),1e-6);
        float distance=abs(y-height)/sqrt(1.0+slope*slope);
        value=1.0-smoothstep((q.x-1.0)*aa,(q.x+1.0)*aa,distance);
    } else if (mode>=2) {
        value*=clamp(y/max(height,1e-6),0.0,1.0);
    }
    return vec4(vec3(value),1);
}
vec4 extend_shape() {
    vec2 axis=p.xy;
    float coordinate=dot(uv-0.5,axis);
    float before=mode==0 ? 0.5*p.w : 0.0;
    float after=p.w-before;
    float shift=clamp(coordinate-p.z,-before,after);
    vec2 point=uv-axis*shift;
    if (any(lessThan(point,vec2(0))) || any(greaterThan(point,vec2(1)))) return vec4(0);
    return texture(a,point);
}
vec4 curvature_smooth() {
    const float weight[5]=float[5](1.0,4.0,6.0,4.0,1.0);
    const float derivative[5]=float[5](-1.0,-2.0,0.0,2.0,1.0);
    vec2 spacing=p.x/vec2(textureSize(a,0));
    float divergence=0.0;
    for (int y=0;y<5;++y) for (int x=0;x<5;++x) {
        vec2 tap=normal_xy(uv+vec2(x-2,y-2)*spacing);
        divergence+=dot(tap,vec2(derivative[x]*weight[y],weight[x]*derivative[y]));
    }
    float signed_curvature=p.y*divergence/128.0;
    float value=mode==0 ? 0.5+0.5*signed_curvature : (mode==1 ? signed_curvature : -signed_curvature);
    return vec4(vec3(clamp(value,0.0,1.0)),1);
}
vec2 height_gradient(bool smooth_kernel) {
    vec2 t=1.0/vec2(textureSize(a,0));
    if (smooth_kernel) return sobel(t)/(8.0*t);
    vec2 dx=vec2(t.x,0), dy=vec2(0,t.y);
    return vec2(covered_luminance(uv+dx)-covered_luminance(uv-dx),
        covered_luminance(uv+dy)-covered_luminance(uv-dy))/(2.0*t);
}
vec3 normal_convention(float flag) {
    return vec3(1,flag>0.5 ? -1.0 : 1.0,1);
}
vec4 normal_tool() {
    vec4 src=texture(a,uv);
    if (mode==0) return vec4(vec3(max(decoded_normal(src.rgb).z,0.0)),src.a);
    if (mode==1) {
        float theta=p.x*(has_mask!=0 ? map_at(b,uv) : 1.0);
        vec3 flip=normal_convention(p.y), n=decoded_normal(src.rgb)*flip;
        n.xy=rotate_to_axis(n.xy,-theta);
        return vec4(0.5+0.5*n*flip,src.a);
    }
    if (mode==2) {
        vec3 n=normalize(vec3(-p.xy*height_gradient(p.w>0.5),1));
        return vec4(0.5+0.5*n*normal_convention(p.z),src.a);
    }
    vec3 flip=normal_convention(p.y);
    vec3 detail=normalize(vec3(-p.x*height_gradient(false),1));
    vec3 blended=reorient_normal(tangent_map(b)*flip,detail);
    return vec4(0.5+0.5*blended*flip,max(src.a,texture(b,uv).a));
}
ivec2 reversed_bits(ivec2 at, int extent) {
    ivec2 reversed=ivec2(0);
    for (int n=extent;n>1;n/=2) {
        reversed=reversed*2+(at%2);
        at/=2;
    }
    return reversed;
}
vec2 complex_product(vec2 x, vec2 y) {
    return vec2(x.x*y.x-x.y*y.y,x.x*y.y+x.y*y.x);
}
vec4 integrate_normals() {
    const float turn=6.28318530718;
    ivec2 at=ivec2(gl_FragCoord.xy), size=textureSize(a,0);
    if (mode==0) {
        vec4 src=texelFetch(a,reversed_bits(at,size.x),0);
        vec3 n=decoded_normal(src.rgb)*normal_convention(p.x);
        vec2 g=n.z>0.0 ? -src.a*n.xy/max(n.z,0.025) : vec2(0);
        return vec4(g.x,0,g.y,0);
    }
    if (mode==1 || mode==3) {
        int width=int(p.x), half_width=width/2, axis=int(p.y);
        int index=at[axis], lane=index%half_width;
        ivec2 even_at=at, odd_at=at;
        even_at[axis]=index/width*width+lane;
        odd_at[axis]=even_at[axis]+half_width;
        vec4 even_value=texelFetch(a,even_at,0), odd_value=texelFetch(a,odd_at,0);
        float phase=turn*float(lane)/p.x*(mode==1 ? -1.0 : 1.0);
        vec2 rotation=vec2(cos(phase),sin(phase))*(index%width<half_width ? 1.0 : -1.0);
        vec4 sum=even_value+vec4(complex_product(odd_value.xy,rotation),complex_product(odd_value.zw,rotation));
        return mode==1 ? 0.5*sum : sum;
    }
    if (mode==2) {
        ivec2 frequency=reversed_bits(at,size.x);
        vec2 k=vec2(frequency)/vec2(size);
        vec2 wave=sin(turn*k)*vec2(size);
        if (frequency.x==size.x/2) wave.x=0.0;
        if (frequency.y==size.y/2) wave.y=0.0;
        float power=dot(wave,wave);
        if (power==0.0) return vec4(0);
        vec4 slopes=texelFetch(a,frequency,0);
        vec2 divergence=wave.x*slopes.xy+wave.y*slopes.zw;
        float band=clamp(4.0*length(min(k,1.0-k)),0.0,1.0);
        float response=mix(1.0,p.x<0.5 ? 1.0-band : band,abs(2.0*p.x-1.0));
        // The least-squares inverse of the centered derivative has multiplier -i*k/|k|^2.
        return vec4(divergence.y,-divergence.x,0,0)*(response/power);
    }
    float height=texelFetch(a,at,0).r;
    if (mode==5) {
        vec2 range=texelFetch(b,ivec2(0),0).rg;
        float span=range.y-range.x;
        height=span>1e-5 ? clamp((height-range.x)/span,0.0,1.0)-0.5 : 0.0;
    }
    return vec4(vec3(0.5+p.x*height),1);
}
vec4 diffusion() {
    vec4 center=texture(a,uv);
    if (mode==0) {
        float coverage=has_mask!=0 ? map_at(b,uv) : center.a;
        if (coverage<0.5) return vec4(0,0,0,-1);
        vec3 value=center.rgb;
        if (p.x==1.0) value=vec3(luminance(value));
        if (p.x==2.0 || p.x==3.0) value.b=0.0;
        return vec4(value,0);
    }
    if (mode==2) return center.a<0.0 ? vec4(0) : vec4(center.rgb,1);
    if (center.a==0.0) return center;
    ivec2 at=ivec2(gl_FragCoord.xy), size=textureSize(a,0);
    float limit=p.y*(p.w>0.5 ? map_at(b,uv) : 1.0);
    float distance=center.a>=0.0 ? center.a : 65504.0;
    float weight=center.a>=0.0 ? 2.0 : 0.0;
    vec3 origin=center.rgb, sum=vec3(0);
    bool periodic=p.z==3.0;
    for (int y=-1;y<=1;++y) for (int x=-1;x<=1;++x) {
        if (x==0 && y==0) continue;
        ivec2 neighbor=at+ivec2(x,y)*int(p.x);
        if (any(lessThan(neighbor,ivec2(0))) || any(greaterThanEqual(neighbor,size))) continue;
        vec4 tap=texelFetch(a,neighbor,0);
        float cost=p.x*(x==0 || y==0 ? 1.0 : 1.41421356);
        float reach=tap.a+cost;
        if (tap.a<0.0 || reach>limit) continue;
        if (weight==0.0) origin=tap.rgb;
        vec3 delta=tap.rgb-origin;
        if (periodic) delta.rg=fract(delta.rg+0.5)-0.5;
        float influence=x==0 || y==0 ? 1.0 : 0.70710678;
        sum+=influence*delta;
        weight+=influence;
        distance=min(distance,reach);
    }
    if (weight==0.0) return center;
    vec3 value=origin+sum/weight;
    if (periodic) value.rg=fract(value.rg);
    if (p.z==4.0) value=0.5+0.5*decoded_normal(value);
    return vec4(value,distance);
}
vec2 reaction_at(ivec2 at, ivec2 size) {
    return texelFetch(a,(at+size)%size,0).rg;
}
vec4 reaction_diffusion() {
    if (mode==0) {
        float seed=clamp(0.5+p.x*(map_at(a,uv)-0.5),0.0,1.0);
        return vec4(1.0-0.5*seed,0.25*seed,0,1);
    }
    ivec2 at=ivec2(gl_FragCoord.xy), size=textureSize(a,0);
    vec2 state=texelFetch(a,at,0).rg;
    if (mode==2) return vec4(vec3(clamp(2.0*state.y,0.0,1.0)),1);
    vec2 neighborhood=vec2(0);
    int reach=int(p.x);
    for (int i=0;i<4;++i) {
        ivec2 axis=i==0 ? ivec2(1,0) : i==1 ? ivec2(0,1) : i==2 ? ivec2(-1,0) : ivec2(0,-1);
        vec2 near=reaction_at(at+axis,size);
        vec2 far=mix(reaction_at(at+axis*reach,size),
            reaction_at(at+axis*(reach+1),size),fract(p.x));
        neighborhood+=mix(near,far,0.5);
    }
    vec2 lap=0.25*neighborhood-state;
    float reaction=state.x*state.y*state.y;
    vec2 delta=vec2(lap.x-reaction+p.y*(1.0-state.x),
        0.5*lap.y+reaction-(p.y+p.z)*state.y);
    return vec4(clamp(state+delta,0.0,1.0),0,1);
}
vec4 color_match() {
    if (mode<2) {
        ivec2 start=2*ivec2(gl_FragCoord.xy), size=textureSize(a,0);
        vec4 sum=vec4(0);
        for (int y=0;y<2;++y) for (int x=0;x<2;++x) {
            ivec2 at=start+ivec2(x,y);
            if (any(greaterThanEqual(at,size))) continue;
            vec4 sample_value=texelFetch(a,at,0);
            sum+=mode==0 ? premultiplied(sample_value) : sample_value;
        }
        return 0.25*sum;
    }
    vec4 src=texture(a,uv);
    vec3 sample_value=oklab(src.rgb), reference, targeted;
    float coverage;
    if (mode==2) {
        reference=oklab(p.rgb);
        targeted=oklab(q.rgb);
        float d=distance(reference,sample_value);
        coverage=q.w>0.0 ? 1.0-smoothstep(p.w,p.w+q.w,d) : float(d<=p.w);
    } else {
        vec4 average=texelFetch(b,ivec2(0),0);
        vec4 mapped=texture(b,uv);
        vec3 from=surface[0].rgb, to=surface[1].rgb;
        if (surface[0].w==0.0 && average.a>0.0) from=average.rgb/average.a;
        if (surface[0].w==2.0 && mapped.a>0.0) from=mapped.rgb;
        vec4 target_sample=texture(mask_tex,uv);
        if (surface[1].w>0.5 && target_sample.a>0.0) to=target_sample.rgb;
        reference=oklab(from);
        targeted=oklab(to);
        coverage=p.x*(has_mask!=0 ? map_at(opacity_tex,uv) : 1.0);
    }
    if (mode==4) return vec4(vec3(src.a*coverage),1);
    if (coverage==0.0 || src.a<=0.0) return src;
    vec3 result=from_oklab(sample_value+coverage*(targeted-reference));
    return vec4(clamp(result,0.0,1.0),src.a);
}
vec4 symmetry() {
    vec4 src=texture(a,uv);
    if (p.y==0.0) return src;
    vec2 point=uv;
    bool reverse_first=p.z>0.5, reverse_second=p.w>0.5;
    bool folded=false;
    if (mode==1) {
        folded=reverse_first ? point.y<0.5 : point.y>0.5;
        if (folded) point.y=1.0-point.y;
    } else if (mode==2 || mode==3 || mode==6) {
        if (mode!=3 && (reverse_first ? point.y<point.x : point.y>point.x)) {
            point=point.yx;
            folded=true;
        }
        if (mode!=2 && ((mode==6 ? reverse_second : reverse_first) ? point.x+point.y<1.0 : point.x+point.y>1.0)) {
            point=1.0-point.yx;
            folded=true;
        }
    } else {
        if (reverse_first ? point.x<0.5 : point.x>0.5) {
            point.x=1.0-point.x;
            if (mode==4) point.y=1.0-point.y;
            folded=true;
        }
        if (mode==5 || mode==7) {
            if (reverse_second ? point.y<0.5 : point.y>0.5) {
                point.y=1.0-point.y;
                folded=true;
            }
            if (mode==7) {
                vec2 quadrant=abs(point-0.5);
                if (quadrant.y>quadrant.x) {
                    point=0.5+quadrant.yx*vec2(reverse_first ? 1.0 : -1.0,reverse_second ? 1.0 : -1.0);
                    folded=true;
                }
            }
        }
    }
    if (!folded) return src;
    vec4 reflected=texture(a,point);
    int transfer=int(p.x);
    if (transfer==0) return mix(src,reflected,p.y);
    vec3 result=src.rgb;
    if (transfer==1) result+=reflected.rgb;
    if (transfer==2) result-=reflected.rgb;
    if (transfer==3) result*=reflected.rgb;
    if (transfer==4) result+=2.0*reflected.rgb-1.0;
    if (transfer==5) result=max(result,reflected.rgb);
    if (transfer==6) result=min(result,reflected.rgb);
    return vec4(mix(src.rgb,result,p.y),src.a);
}
vec4 project_baked_maps() {
    vec4 position=texture(a,uv), encoded=texture(b,uv);
    float coverage=min(position.a,encoded.a);
    vec3 normal=encoded.rgb*2.0-1.0;
    if (coverage<=0.0 || dot(normal,normal)<1e-6) return vec4(0);
    normal=normalize(normal);
    if (mode<4) {
        vec3 weight;
        if (mode==0) {
            vec3 axes=abs(normal);
            weight=pow(axes/max(axes.x,max(axes.y,axes.z)),vec3(p.y));
            weight/=dot(weight,vec3(1));
        } else {
            weight=vec3(mode==1,mode==2,mode==3);
        }
        vec3 flip=p.w>0.5 ? vec3(lessThan(normal,vec3(0)))*-2.0+1.0 : vec3(1);
        vec3 point=(position.rgb-0.5)*p.x;
        vec4 sx=weight.x>0.0 ? sample_repeat_tex(mask_tex,0.5+rotate_to_axis(point.yz*vec2(flip.x,1),p.z),true) : vec4(0);
        vec4 sy=weight.y>0.0 ? sample_repeat_tex(opacity_tex,0.5+rotate_to_axis(point.zx*vec2(flip.y,1),p.z),true) : vec4(0);
        vec4 sz=weight.z>0.0 ? sample_repeat_tex(emission_tex,0.5+rotate_to_axis(point.xy*vec2(flip.z,1),p.z),true) : vec4(0);
        vec3 alpha=weight*vec3(sx.a,sy.a,sz.a);
        float total=dot(alpha,vec3(1));
        if (total<=0.0) return vec4(0);
        return vec4((sx.rgb*alpha.x+sy.rgb*alpha.y+sz.rgb*alpha.z)/total,total*coverage);
    }
    vec4 sampled_origin=surface[0].w>0.5 ? texture(a,surface[1].xy) : vec4(surface[0].xyz,1);
    if (sampled_origin.a<=0.0) return vec4(0);
    vec3 offset=position.rgb-sampled_origin.rgb;
    int axis=(mode-4)/2;
    float facing_sign=(mode%2)==0 ? 1.0 : -1.0;
    vec2 point=axis==0 ? offset.yz : (axis==1 ? offset.zx : offset.xy);
    point=0.5+rotate_to_axis(point*vec2(facing_sign,1),p.z)/p.xy;
    if (any(lessThan(point,vec2(0))) || any(greaterThan(point,vec2(1)))) return vec4(0);
    float depth=abs(offset[axis]), facing=normal[axis]*facing_sign;
    float depth_fade=min(q.x,p.w), normal_fade=min(q.z,1.0-q.y);
    float depth_mask=depth_fade>0.0 ? 1.0-smoothstep(p.w-depth_fade,p.w,depth) : float(depth<=p.w);
    float face_mask=normal_fade>0.0 ? smoothstep(q.y,q.y+normal_fade,facing) : float(facing>=q.y);
    coverage*=depth_mask*face_mask;
    if (coverage<=0.0) return vec4(0);
    vec4 decal=texture(mask_tex,point);
    return vec4(decal.rgb,decal.a*coverage);
}
float directional_noise() {
    if (mode<2) {
        vec2 grid=p.xz;
        vec2 point=fract((mode==1 ? vec2(uv.y,1.0-uv.x) : uv)+fract(q.xy))*grid-0.5;
        vec2 cell=floor(point), f=fract(point);
        vec2 w=p.w>0.0 ? clamp((f-0.5)/p.w+0.5,0.0,1.0) : step(vec2(0.5),f);
        if (q.z>0.5) w=w*w*(3.0-2.0*w);
        float a0=random_at(mod(cell,grid)), a1=random_at(mod(cell+vec2(1,0),grid));
        float b0=random_at(mod(cell+vec2(0,1),grid)), b1=random_at(mod(cell+1.0,grid));
        return mix(mix(a0,a1,w.x),mix(b0,b1,w.x),w.y);
    }
    vec2 point=fract(uv+fract(surface[0].xy))*p.x, home=floor(point);
    float total=0.0;
    for (int y=-2;y<=2;++y) for (int x=-2;x<=2;++x) {
        vec2 cell=home+vec2(x,y), id=mod(cell,p.x);
        vec2 jitter=vec2(random_at(id+vec2(173,131)),random_at(id+vec2(179,211)));
        vec2 delta=point-(cell+0.5+0.9*q.x*(jitter-0.5));
        float angle=p.z+p.w*(2.0*random_at(id+vec2(223,101))-1.0);
        vec2 local=rotate_to_axis(delta,angle)/q.yz;
        float radius=dot(local,local);
        if (radius>=1.0) continue;
        float pulse=1.0-radius;
        if (mode==3) pulse*=pulse;
        if (mode==4) {
            float strand=sin(local.y*3.14159265);
            pulse*=strand*strand;
        }
        if (mode==5) {
            float gaps=cos(9.0*local.x+6.2831853*random_at(id));
            pulse*=0.4+0.6*gaps*gaps;
        }
        total+=pulse*(0.35+0.65*random_at(id+vec2(109,149)));
    }
    return 1.0-exp(-1.4*total);
}
vec4 mapped_transform() {
    ivec2 size=textureSize(a,0);
    if (mode==0) {
        vec2 extent=vec2(size);
        vec2 point=floor(uv*extent)+0.5-round(p.yz*extent)-0.5*extent;
        int angle=int(p.w), mirror=int(q.x);
        if (angle==1) point=vec2(point.y,-point.x);
        if (angle==2) point=-point;
        if (angle==3) point=vec2(-point.y,point.x);
        if ((mirror&1)!=0) point.x=-point.x;
        if ((mirror&2)!=0) point.y=-point.y;
        return texelFetch(a,ivec2(mod(floor(point*p.x+0.5*extent),extent)),0);
    }
    if (mode==1) {
        vec4 pivot=texture(mask_tex,uv), rotation=texture(b,uv);
        vec2 center=pivot.a>0.0 ? pivot.rg : p.zw;
        float angle=p.x*luminance(rotation.rgb)*rotation.a+p.y;
        if (angle==0.0) return texture(a,uv);
        vec2 point=center+rotate_to_axis(uv-center,-angle);
        if (q.x==0.0) {
            if (q.y==0.0) return sample_repeat(point,true);
            point=fract(point);
        } else if (any(lessThan(point,vec2(0))) || any(greaterThan(point,vec2(1)))) {
            return surface[0];
        }
        return q.y>0.0 ? texelFetch(a,min(ivec2(point*vec2(size)),size-1),0) : texture(a,point);
    }
    vec4 src=texture(a,uv);
    vec2 point=uv-p.xy;
    if (p.z==0.0 || any(lessThan(point,vec2(0))) || any(greaterThan(point,vec2(1)))) return src;
    float mask=1.0;
    if (has_mask!=0) {
        mask=map_at(b,uv);
        if (p.w>0.0) {
            vec2 radius=p.w/vec2(textureSize(b,0));
            float sum=4.0*mask;
            for (int y=-1;y<=1;++y) for (int x=-1;x<=1;++x) {
                if (x==0 && y==0) continue;
                float weight=(x==0 || y==0) ? 2.0 : 1.0;
                sum+=weight*map_at(b,uv+vec2(x,y)*radius);
            }
            mask=sum/16.0;
        }
    }
    vec4 top=texture(a,point);
    top.a*=mask*p.z;
    return top.a<=0.0 ? src : straight_average(premultiplied(top)+(1.0-top.a)*premultiplied(src),1.0);
}
vec3 blackbody_xyz(float kelvin) {
    // Piecewise CIE xy fit to the Planckian locus, valid from 1667 to 25000 K.
    float t=1000.0/kelvin;
    float x=kelvin<4000.0 ? ((-0.2661239*t-0.2343580)*t+0.8776956)*t+0.179910
                          : ((-3.0258469*t+2.1070379)*t+0.2226347)*t+0.240390;
    float y;
    if (kelvin<2222.0) y=((-1.1063814*x-1.3481102)*x+2.18555832)*x-0.20219683;
    else if (kelvin<4000.0) y=((-0.9549476*x-1.37418593)*x+2.09137015)*x-0.16748867;
    else y=((3.081758*x-5.8733867)*x+3.75112997)*x-0.37001483;
    return vec3(x, y, 1.0-x-y)/y;
}
vec4 color_temperature() {
    const mat3 xyz_to_rgb=mat3(3.2404542,-0.9692660,0.0556434,
        -1.5371385,1.8760108,-0.2040259, -0.4985314,0.0415560,1.0572252);
    if (mode==0) {
        vec3 rgb=max(xyz_to_rgb*blackbody_xyz(p.x),0.0);
        return vec4(rgb/max(rgb.r,max(rgb.g,rgb.b)),1);
    }
    vec4 src=texture(a,uv);
    if (mode==2) return vec4(clamp(src.rgb*exp2(p.x),-65504.0,65504.0),src.a);
    if (p.x==p.y && p.z==0.0) return src;

    const mat3 rgb_to_xyz=mat3(0.4124564,0.2126729,0.0193339,
        0.3575761,0.7151522,0.1191920, 0.1804375,0.0721750,0.9503041);
    const mat3 bradford=mat3(0.8951,-0.7502,0.0389,
        0.2664,1.7135,-0.0685, -0.1614,0.0367,1.0296);
    const mat3 inv_bradford=mat3(0.9869929,0.4323053,-0.0085287,
        -0.1470543,0.5183603,0.0400428, 0.1599627,0.0492912,0.9684867);
    vec3 rgb=p.w>0.5 ? linear_rgb(src.rgb) : src.rgb;
    if (p.x!=p.y) {
        vec3 gain=(bradford*blackbody_xyz(p.y))/(bradford*blackbody_xyz(p.x));
        rgb=xyz_to_rgb*inv_bradford*(gain*(bradford*rgb_to_xyz*rgb));
    }
    rgb.g*=exp2(p.z);
    rgb=p.w>0.5 ? srgb(clamp(rgb,0.0,1.0)) : clamp(rgb,-65504.0,65504.0);
    return vec4(rgb,src.a);
}
float baked_mask() {
    if (mode==0) {
        ivec2 size=textureSize(a,0);
        vec4 id=texelFetch(a,min(ivec2(uv*vec2(size)),size-1),0);
        float nearest=2.0;
        for (int i=0;i<int(p.x);++i) {
            vec3 d=abs(id.rgb-surface[i].rgb);
            nearest=min(nearest,max(d.r,max(d.g,d.b)));
        }
        return id.a*(p.z>0.0 ? 1.0-smoothstep(p.y,p.y+p.z,nearest) : float(nearest<=p.y));
    }
    vec4 source=texture(a,uv);
    if (source.a<=0.0) return 0.0;
    if (mode==1) {
        vec4 variation=texture(b,uv);
        float height=source[int(p.w)]+(q.x>0.5 ? (2.0*luminance(variation.rgb)-1.0)*variation.a*p.z : 0.0);
        float amount=p.y>0.0 ? smoothstep(p.x-0.5*p.y,p.x+0.5*p.y,height) : step(p.x,height);
        if (q.y<0.5) amount=1.0-amount;
        return amount*source.a*q.z*(has_mask!=0 ? map_at(mask_tex,uv) : 1.0);
    }
    vec3 normal=normal_or(2.0*source.rgb-1.0,vec3(0));
    return pow(clamp(dot(normal,p.xyz),0.0,1.0),p.w)*source.a*q.x;
}
vec4 material_maps() {
    if (mode==0) return has_mask!=0 ? texture(a,uv) : p;
    int mix_mode=int(p.w);
    float weight=p.x;
    if (mix_mode==1) {
        vec4 h0=q.w>0.5 ? texture(mask_tex,uv) : vec4(0.5,0.5,0.5,1);
        vec4 h1=surface[1].x>0.5 ? texture(opacity_tex,uv) : vec4(0.5,0.5,0.5,1);
        float delta=luminance(h1.rgb)-luminance(h0.rgb)+p.y;
        float decision=p.z>0.0 ? smoothstep(-p.z,p.z,delta) : step(0.0,delta);
        weight*=h1.a*(h0.a<=0.0 ? 1.0 : decision);
    } else if (mix_mode==0 && q.w>0.5) {
        weight*=map_at(mask_tex,uv);
    } else if (mix_mode>=2) {
        weight=float(mix_mode==3);
    }
    if (q.x==2.0) return vec4(vec3(weight),1);
    vec4 a_map=q.y>0.5 ? texture(a,uv) : surface[0];
    vec4 b_map=q.z>0.5 ? texture(b,uv) : surface[0];
    if (weight<=0.0) return a_map;
    if (weight>=1.0) return b_map;
    vec4 sum=mix(premultiplied(a_map),premultiplied(b_map),weight);
    if (q.x!=1.0) return straight_average(sum,1.0);
    if (sum.a<=0.0) return vec4(0);
    return vec4(0.5+0.5*normal_or(2.0*sum.rgb/sum.a-1.0,vec3(0,0,1)),sum.a);
}
vec4 material_calibration() {
    if (mode==0) {
        vec4 ior=texture(a,uv);
        float dst=has_mask!=0 && ior.a>0.0 ? 1.0+4.0*clamp(luminance(ior.rgb),0.0,1.0) : p.x;
        float ratio=(dst-p.y)/(dst+p.y);
        return vec4(vec3(ratio*ratio),1);
    }
    vec4 src=texture(a,uv);
    if (src.a<=0.0) return mode==3 ? vec4(0,0,0,1) : src;
    bool metallic=has_mask!=0 && map_at(b,uv)>=0.5;
    vec3 bounded=clamp(src.rgb,0.0,1.0);
    float peak=max(bounded.r,max(bounded.g,bounded.b));
    float score=metallic ? peak : luminance(bounded);
    float lo=metallic ? p.z : min(p.x,p.y), hi=metallic ? 1.0 : max(p.x,p.y);
    bool too_dark=score<lo-p.w || any(lessThan(src.rgb,vec3(-p.w)));
    bool too_bright=score>hi+p.w || any(greaterThan(src.rgb,vec3(1.0+p.w)));
    bool invalid=too_dark || too_bright;
    if (mode==2) return vec4(too_bright ? vec3(1,0,0) : (too_dark ? vec3(0,0,1) : vec3(0,1,0)),src.a);
    if (mode==3) return vec4(vec3(float(invalid)*src.a),1);
    if (!invalid || q.x==0.0) return src;
    vec3 corrected=bounded;
    if (score<lo) corrected=mix(bounded,vec3(1),(lo-score)/(1.0-score));
    else if (score>hi) corrected=bounded*hi/score;
    return vec4(mix(src.rgb,corrected,q.x),src.a);
}
vec2 cellular_seed(vec2 cell) {
    vec2 key=mod(cell,p.x)+p.y*vec2(1,3);
    return cell+0.5+p.z*0.999*(cell_random(key)-0.5);
}
vec4 cellular_pattern() {
    vec2 point=uv*p.x, origin=floor(point);
    vec2 winner=origin, seed=vec2(0);
    float nearest=1e9;
    for (int y=-2;y<=2;++y) for (int x=-2;x<=2;++x) {
        vec2 cell=origin+vec2(x,y);
        vec2 candidate=cellular_seed(cell);
        vec2 delta=candidate-point;
        float d=dot(delta,delta);
        if (d<nearest) { nearest=d; seed=candidate; winner=cell; }
    }
    vec2 key=mod(winner,p.x)+p.y*vec2(1,3);
    vec4 result;
    if (mode==2) {
        result=has_mask!=0 ? sample_repeat_tex(a,seed/p.x,true)
            : vec4(vec3(random_at(key+vec2(37,47)+q.y*vec2(7,11))),1);
    } else {
        float edge=1e9;
        for (int y=-3;y<=3;++y) for (int x=-3;x<=3;++x) {
            vec2 cell=origin+vec2(x,y);
            if (all(equal(cell,winner))) continue;
            vec2 other=cellular_seed(cell);
            edge=min(edge,dot(0.5*((seed-point)+(other-point)),normalize(other-seed)));
        }
        float feather=mode==1 ? q.x*mix(0.35,1.0,random_at(key+vec2(19,29))) : 0.0;
        float value=feather>0.0 ? smoothstep(p.w,p.w+feather,edge) : step(p.w,edge);
        result=vec4(vec3(value),1);
    }
    if (q.z>0.5) result.rgb=1.0-result.rgb;
    return result;
}
vec4 fxaa_read(ivec2 point, ivec2 hi) {
    vec4 value=texelFetch(a,clamp(point,ivec2(0),hi),0);
    return vec4(value.rgb*value.a,value.a);
}
vec4 fxaa_linear(ivec2 center, vec2 offset, ivec2 hi) {
    ivec2 lo=center+ivec2(floor(offset));
    vec2 f=fract(offset);
    return mix(mix(fxaa_read(lo,hi),fxaa_read(lo+ivec2(1,0),hi),f.x),
        mix(fxaa_read(lo+ivec2(0,1),hi),fxaa_read(lo+ivec2(1,1),hi),f.x),f.y);
}
vec2 fxaa_signal(vec4 pixel) {
    return vec2(luminance(pixel.rgb),pixel.a);
}
vec4 fxaa() {
    ivec2 size=textureSize(a,0), hi=size-1;
    ivec2 at=clamp(ivec2(uv*vec2(size)),ivec2(0),hi);
    vec4 center=texelFetch(a,at,0);
    if (p.x<=0.0) return center;
    vec4 premult=vec4(center.rgb*center.a,center.a);
    vec2 low=fxaa_signal(premult), high=low;
    mat2 gradient=mat2(0);
    for (int y=-1;y<=1;++y) for (int x=-1;x<=1;++x) {
        if (x==0 && y==0) continue;
        vec2 signal=fxaa_signal(fxaa_read(at+ivec2(x,y),hi));
        low=min(low,signal);
        high=max(high,signal);
        gradient[0]+=float(x*(y==0 ? 2 : 1))*signal;
        gradient[1]+=float(y*(x==0 ? 2 : 1))*signal;
    }
    vec2 span=high-low;
    if (max(span.x,span.y)<=max(p.y,1e-6)) return center;
    int use_alpha=span.y>span.x ? 1 : 0;
    vec2 tangent=vec2(-gradient[1][use_alpha],gradient[0][use_alpha]);
    float extent=max(abs(tangent.x),abs(tangent.y));
    if (extent<1e-6) return center;
    tangent*=0.75/extent;
    vec4 edge=0.5*(fxaa_linear(at,tangent,hi)+fxaa_linear(at,-tangent,hi));
    vec4 filtered=mix(premult,edge,p.x);
    return filtered.a>0.0 ? vec4(filtered.rgb/filtered.a,filtered.a) : vec4(0);
}
float curvature_band(float magnitude, float threshold, float feather) {
    if (magnitude<=0.0) return 0.0;
    float upper=min(threshold+feather,1.0);
    return upper>threshold ? smoothstep(threshold,upper,magnitude) : step(threshold,magnitude);
}
float deposition_noise() {
    return 0.65*periodic_noise(uv*p.x,p.x,0)+0.35*periodic_noise(uv*(p.x*3.0),p.x*3.0,0);
}
float curvature_mask() {
    vec4 curvature=texture(a,uv);
    if (curvature.a<=0.0) return 0.0;
    float bend=2.0*clamp(luminance(curvature.rgb),0.0,1.0)-1.0;
    float value=max(p.z*curvature_band(bend,p.w,q.x),
        q.y*curvature_band(-bend,q.z,surface[0].x));
    if (surface[0].y>0.0 && value>0.0) {
        float variation=surface[0].z>0.5 ? map_at(b,uv) : deposition_noise();
        value*=mix(1.0,variation,surface[0].y);
    }
    return value*curvature.a*(has_mask!=0 ? map_at(mask_tex,uv) : 1.0);
}
float deposition_mask() {
    vec4 ao=texture(a,uv);
    vec4 geometry=mode==0 ? texture(b,uv) : texture(mask_tex,uv);
    float coverage=min(ao.a,geometry.a);
    if (coverage<=0.0) return 0.0;
    float occlusion=1.0-clamp(luminance(ao.rgb),0.0,1.0);
    float value;
    if (mode==0) {
        float bend=2.0*clamp(luminance(geometry.rgb),0.0,1.0)-1.0;
        value=max(occlusion*q.y,max(-bend,0.0)*q.z)*(1.0-max(bend,0.0)*q.z);
    } else {
        float up=max(normal_or(geometry.rgb*2.0-1.0,vec3(0)).y,0.0);
        value=mix(1.0,up,q.z)*mix(1.0,occlusion,q.y);
    }
    value=clamp((value-q.x)/max(1.0-q.x,0.00001),0.0,1.0);
    if (value<=0.0) return 0.0;
    if (p.z>0.0) {
        float variation=q.w>0.5 ? map_at(opacity_tex,uv) : deposition_noise();
        value*=mix(1.0,variation,p.z);
    }
    return value*p.w*coverage*(has_mask!=0 ? map_at(emission_tex,uv) : 1.0);
}
vec4 crop_maps() {
    if (has_mask==0) return surface[0];
    mat2 rotation=mat2(q.y,q.x,-q.x,q.y);
    vec2 point=p.xy+rotation*((uv-0.5)*p.zw);
    if (any(lessThan(point,vec2(0))) || any(greaterThan(point,vec2(1)))) return surface[0];
    vec4 src=texture(a,point);
    if (mode==1) {
        vec3 flip=normal_convention(q.z), n=decoded_normal(src.rgb)*flip;
        n.xy=(transpose(rotation)*n.xy)*p.zw;
        src.rgb=0.5+0.5*normalize(n)*flip;
    }
    return src;
}
float polygon_slices() {
    if (q.y<=0.0) return 0.0;
    vec2 point=fract(uv*p.w)-0.5;
    float half_angle=3.14159265359/p.x;
    float theta=(dot(point,point)>0.0 ? atan(point.y,point.x) : 0.0)-p.z;
    float angle=mod(theta+half_angle,2.0*half_angle)-half_angle;
    float shift=q.x*p.y*0.45;
    float apothem=(p.y-shift)*cos(half_angle);
    vec2 local=length(point)*vec2(cos(angle),sin(angle))-vec2(shift,0.0);
    vec2 slice_center=vec2(2.0*apothem/3.0,0.0);
    local=slice_center+(local-slice_center)/q.y;
    float distance=local.x-apothem;
    if (q.x>0.0 || q.y<1.0)
        distance=max(distance,abs(local.y)*cos(half_angle)-local.x*sin(half_angle));
    float aa=max(0.5*p.w*max(fwidth(uv.x),fwidth(uv.y)),1e-6);
    float coverage=1.0-smoothstep(-aa,aa,distance*q.y);
    if (mode==0) return coverage;
    float ramp=pow(clamp(1.0-local.x/apothem,0.0,1.0),exp2(3.0*q.z));
    return coverage*mix(1.0,mode==1 ? ramp : 1.0-ramp,q.w);
}
vec4 spec_gloss() {
    vec4 base=surface[1].x>0.5 ? texture(a,uv) : surface[0];
    vec3 rgb=clamp(base.rgb,0.0,1.0);
    float metal=surface[1].y>0.5 ? clamp(luminance(texture(b,uv).rgb),0.0,1.0) : p.x;
    float roughness=surface[1].z>0.5 ? clamp(luminance(texture(mask_tex,uv).rgb),0.0,1.0) : p.y;
    float f0=surface[1].w>0.5 ? clamp(luminance(texture(opacity_tex,uv).rgb),0.0,1.0) : p.z;
    vec3 specular=mix(vec3(f0),rgb,metal);
    float gloss=1.0-roughness;
    if (mode==1) return vec4(specular,base.a);
    if (mode==2) return vec4(vec3(gloss),base.a);
    if (mode==3) return vec4(specular,gloss);
    return vec4(rgb*(1.0-metal),base.a);
}
float waveform() {
    float aa=max(0.5*max(fwidth(uv.x),fwidth(uv.y)),1e-6);
    float column=uv.x*p.x, index=floor(column), phase=fract((index+0.5)/p.x+fract(p.w));
    float value=0.0;
    if (mode==0) value=periodic_noise(vec2(phase*p.z,0.0),p.z,0);
    else if (mode==1) value=0.5+0.5*cos(6.28318530718*phase*p.z);
    else if (has_mask!=0) value=map_at(a,vec2(phase,0.5));
    else return 0.0;
    value=mix(value,random_at(vec2(index,163)),q.z);
    float half_height=0.5*mix(min(q.x,q.y),max(q.x,q.y),value);
    if (half_height<=0.0) return 0.0;
    float half_width=0.5*surface[0].z/p.x;
    float center=surface[0].x>0.5 ? half_height : 0.5;
    vec2 point=abs(vec2((fract(column)-0.5)/p.x,uv.y-center));
    vec2 local=point/vec2(half_width,half_height);
    float shape=surface[0].y;
    float d=shape<0.5 ? max(point.x-half_width,point.y-half_height)
        : (shape<1.5 ? length(local)-1.0 : local.x+local.y-1.0)*min(half_width,half_height);
    return 1.0-smoothstep(-aa,aa,d);
}
float blue_noise() {
    vec2 at=floor(uv*p.z);
    float center=normal_sample(at), average=0.0;
    if (p.x>0.0) {
        for (int y=-1;y<=1;++y) for (int x=-1;x<=1;++x) {
            if (x==0 && y==0) continue;
            float weight=x==0 || y==0 ? 0.125 : 0.0625;
            average+=weight*normal_sample(mod(at+vec2(x,y),p.z));
        }
    }
    float gain=1.0-0.25*p.x;
    float sigma=sqrt(gain*gain+0.078125*p.x*p.x);
    float value=(gain*center-p.x*average)/sigma;
    return 1.0/(1.0+exp(-1.702*value));
}
float plasma() {
    float phase=fract(q.x)*6.28318530718;
    vec2 point=uv*p.x+vec2(cos(phase),sin(phase))*0.8;
    vec2 bend=vec2(periodic_noise(point+vec2(19.3,28.7),p.x,1),
        periodic_noise(point+vec2(53.7,11.3),p.x,1));
    float field=periodic_noise(point+bend*p.z,p.x,2);
    float valley=abs(field)/p.w;
    return 1.0-exp(-valley*valley);
}
vec4 hald_texel(ivec3 coord, int side, int width) {
    // Native PNG rows are uploaded top-first, unlike a graph texture.
    int index=coord.x+side*(coord.y+side*coord.z);
    return texelFetch(b,ivec2(index%width,index/width),0);
}
vec4 hald_clut() {
    vec4 src=texture(a,uv);
    if (has_mask==0 || p.x<=0.0) return src;
    int width=textureSize(b,0).x;
    int level=int(round(pow(float(width),1.0/3.0)));
    int side=level*level;
    vec3 rgb=clamp(src.rgb,0.0,1.0);
    vec3 point=(mode==1 ? srgb(rgb) : rgb)*float(side-1);
    ivec3 lo=ivec3(floor(point)), hi=min(lo+1,ivec3(side-1));
    vec3 f=fract(point);
    vec4 z0=mix(
        mix(hald_texel(lo,side,width),hald_texel(ivec3(hi.x,lo.yz),side,width),f.x),
        mix(hald_texel(ivec3(lo.x,hi.y,lo.z),side,width),hald_texel(ivec3(hi.xy,lo.z),side,width),f.x),f.y);
    vec4 z1=mix(
        mix(hald_texel(ivec3(lo.xy,hi.z),side,width),hald_texel(ivec3(hi.x,lo.y,hi.z),side,width),f.x),
        mix(hald_texel(ivec3(lo.x,hi.yz),side,width),hald_texel(hi,side,width),f.x),f.y);
    vec4 graded=mix(z0,z1,f.z);
    vec3 result=mode==1 ? linear_rgb(graded.rgb) : graded.rgb;
    return vec4(mix(src.rgb,result,p.x*(p.y>0.5 ? graded.a : 1.0)),src.a);
}
float mosaic_height(ivec2 at) {
    vec4 sample_value=texelFetch(b,at,0);
    return luminance(sample_value.rgb)*sample_value.a;
}
vec4 mosaic_warp() {
    int steps=int(round(p.y));
    if (steps==0 || p.x<1.0 || p.z<=0.0) return texture(a,uv);
    const ivec2 offsets[8]=ivec2[8](ivec2(1,0),ivec2(0,1),ivec2(-1,0),ivec2(0,-1),
        ivec2(1,1),ivec2(-1,1),ivec2(-1,-1),ivec2(1,-1));
    ivec2 size=textureSize(b,0);
    ivec2 origin=ivec2(gl_FragCoord.xy), at=origin;
    float highest=mosaic_height(at);
    int stride=int(ceil(p.x/float(steps)));
    for (int step_id=0;step_id<steps;++step_id) {
        ivec2 best=at;
        for (int k=0;k<8;++k) {
            ivec2 next=clamp(at+offsets[k]*stride,ivec2(0),size-1);
            vec2 delta=vec2(next-origin);
            if (dot(delta,delta)>p.x*p.x) continue;
            float value=mosaic_height(next);
            if (value>highest+0.000001) { highest=value; best=next; }
        }
        if (all(equal(best,at))) {
            if (stride==1) break;
            stride/=2;
        } else at=best;
    }
    return texture(a,uv+p.z*vec2(at-origin)/vec2(size));
}
float height_horizon(float azimuth, float height) {
    vec2 step_uv=vec2(cos(azimuth),sin(azimuth))/vec2(textureSize(a,0));
    int count=min(int(round(p.y)),int(ceil(p.x)));
    float horizon=0.0;
    for (int i=1;i<=count;++i) {
        vec2 offset=step_uv*(p.x*float(i)/float(count));
        vec2 point=uv+offset;
        if (q.w==0.0 && (any(lessThan(point,vec2(0))) || any(greaterThanEqual(point,vec2(1))))) break;
        vec4 blocker=q.w>0.0 ? sample_repeat_tex(a,point,true) : texture(a,point);
        if (blocker.a<=0.0) continue;
        float rise=(luminance(blocker.rgb)-height-q.y)*q.x;
        horizon=max(horizon,rise/max(length(offset),1e-6));
    }
    return horizon;
}
float height_shadow_visibility() {
    vec4 receiver=texture(a,uv);
    if (receiver.a<=0.0 || p.x<=0.0 || q.x<=0.0) return 1.0;
    float height=luminance(receiver.rgb);
    if (q.z<=0.0) return step(height_horizon(p.z,height),tan(p.w));
    float visibility=0.0;
    for (int i=-2;i<=2;++i) {
        float offset=float(i)*0.4;
        float elevation=atan(height_horizon(p.z+q.z*offset,height));
        float span=q.z*sqrt(1.0-offset*offset);
        float bottom=max(0.0,p.w-span);
        float top=min(1.5707963,p.w+span);
        visibility+=1.0-smoothstep(bottom,top,elevation);
    }
    return visibility/5.0;
}
vec4 height_ambient_visibility() {
    vec4 receiver=texture(a,uv);
    vec3 normal=vec3(0,0,1);
    float visibility=1.0;
    if (receiver.a>0.0 && p.x>0.0 && q.x>0.0) {
        float height=luminance(receiver.rgb);
        float min_angle=1.5707963-p.w;
        float max_weight=cos(min_angle)*cos(min_angle);
        int rays=int(round(p.z));
        float weight=0.0;
        vec3 moment=vec3(0);
        for (int i=0;i<rays;++i) {
            float angle=6.2831853*float(i)/float(rays);
            float horizon=max(min_angle,atan(height_horizon(angle,height)));
            float c=cos(horizon), s=sin(horizon);
            weight+=c*c;
            // First moment of cosine-weighted directions above this horizon.
            moment+=vec3(vec2(cos(angle),sin(angle))*c*c*c,1.0-s*s*s);
        }
        visibility=clamp(weight/(float(rays)*max_weight),0.0,1.0);
        if (length(moment)>0.000001) normal=normalize(moment);
    }
    if (mode==2) normal.y=-normal.y;
    return vec4(mode==0 ? vec3(visibility) : 0.5+0.5*normal,1.0);
}
float fiber_strands() {
    vec2 point=(q.y>0.5 ? uv.yx : uv)*p.xy;
    float aa=max(0.01,0.65*fwidth(point.x));
    float cell=floor(point.x);
    float sum=0.0;
    for (int off=-2;off<=2;++off) {
        float strand=cell+float(off);
        float key=mod(strand,p.x);
        float phase=random_at(vec2(key,q.x));
        float gain=random_at(vec2(key,q.x+7919.0));
        float cycle=point.y+phase*p.w;
        float region=floor(cycle);
        float t=fract(cycle);
        float shift=(phase-0.5)*p.w*0.65;
        float radius=0.5*p.z;
        float amplitude=mix(1.0,0.35+0.65*gain,p.w);
        if (mode==1) {
            shift+=0.45*sin(6.2831853*cycle);
        } else if (mode==2) {
            float bend=sin(3.14159265*t);
            shift+=0.65*bend*cos(6.2831853*phase);
            radius*=sin(3.14159265*t);
            amplitude*=smoothstep(0.0,0.18,t)*(1.0-smoothstep(0.55,1.0,t));
        } else if (mode==3) {
            float variation=random_at(vec2(key+mod(region,p.y)*131.0,q.x+1723.0));
            shift+=0.42*sin(6.2831853*(cycle+gain));
            radius*=0.5+0.5*variation;
            amplitude*=smoothstep(0.05,0.23,t)*(1.0-smoothstep(0.42+0.4*variation,0.98,t));
        }
        float distance=abs(point.x-(strand+0.5+shift));
        float profile=1.0-smoothstep(max(0.0,radius-aa),radius+aa,distance);
        sum=max(sum,profile*amplitude);
    }
    return sum;
}
vec2 diagonal_lattice(vec2 point) {
    return vec2(point.x+point.y,point.y-point.x);
}
float mesh_blocks() {
    vec2 point=(mode==1 ? diagonal_lattice(uv) : uv)*p.xy;
    vec2 box_size=0.5*p.zw;
    vec2 cell=abs(fract(point)-0.5);
    if (mod(floor(point.x)+floor(point.y),2.0)>0.5) box_size=box_size.yx;
    vec2 inside=box_size-cell;
    vec2 aa=max(0.5*fwidth(point),vec2(1e-6));
    vec2 coverage=smoothstep(-aa,aa,inside);
    float bevel=q.x>0.0 ? smoothstep(0.0,q.x,min(inside.x,inside.y)) : 1.0;
    return coverage.x*coverage.y*bevel;
}
float hex_cells() {
    const vec2 lattice=vec2(1.0,1.732050808);
    vec2 point=uv*p.xy*lattice;
    vec2 a0=mod(point,lattice)-0.5*lattice;
    vec2 b0=mod(point+0.5*lattice,lattice)-0.5*lattice;
    vec2 cell=abs(dot(a0,a0)<dot(b0,b0) ? a0 : b0);
    float radius=0.5*(1.0-p.z);
    float dist=mode==0 ? length(cell) : max(cell.x,dot(cell,vec2(0.5,0.866025404)));
    float aa=0.5*max(fwidth(point.x),fwidth(point.y));
    float t=clamp(dist/radius,0.0,1.0);
    float shape=mode==0 ? sqrt(1.0-t*t) : 1.0-t;
    float mask=mode==1 && p.z==0.0 ? 1.0 : 1.0-smoothstep(radius-aa,radius+aa,dist);
    return mask*mix(1.0,shape,p.w);
}
float arc_pavement() {
    vec2 tile=uv*p.xy;
    float arch=floor(tile.x);
    float x=fract(tile.x)-0.5;
    const float radius=0.64;
    float radial=sqrt(radius*radius-x*x);
    float rise=radial-sqrt(radius*radius-0.25);
    float sweep=2.0*asin(0.5/radius);
    float u=0.5+asin(x/radius)/sweep;
    vec2 brick=vec2(u*p.z,tile.y-3.0*p.w*rise);
    vec2 id=floor(brick);
    vec2 cell=abs(fract(brick)-0.5);
    vec2 footprint=fwidth(tile);
    vec2 aa=clamp(0.5*vec2(footprint.x*p.z/(radial*sweep),
        footprint.y+footprint.x*3.0*p.w*abs(x)/radial),vec2(0.00001),vec2(0.25));
    float edge=0.5*(1.0-q.x);
    vec2 mask=q.x>0.0 ? 1.0-smoothstep(vec2(edge)-aa,vec2(edge)+aa,cell) : vec2(1);
    vec2 key=vec2(mod(id.x,p.z)+arch*p.z,mod(id.y,p.y))+q.z*vec2(1,7);
    return mask.x*mask.y*(1.0-0.65*q.y*random_at(key));
}
void main() {
    if (op==52) {
        color=flood_labels();
    } else if (op==53) {
        color=region_color();
    } else if (op==54) {
        color=region_coordinates();
    } else if (op==55) {
        color=region_index();
    } else if (op==56) {
        color=color_mask();
    } else if (op==57) {
        vec2 g=height_gradient(true);
        if (mode==1) g.y=-g.y;
        vec3 normal=normalize(vec3(-p.x*g,1));
        color=vec4(0.5+0.5*normal,texture(a,uv).a);
    } else if (op==58) {
        color=auto_crop();
    } else if (op==59) {
        color=uv_distortion();
    } else if (op==60) {
        const float turn=6.28318530718;
        if (mode==0) {
            float angle=turn*(uv.x+p.x);
            color=texture(a,0.5+0.5*uv.y*vec2(cos(angle),sin(angle)));
        } else {
            vec2 polar=(uv-0.5)*2.0;
            float radius=length(polar);
            float angle=radius>0.0 ? atan(polar.y,polar.x)/turn-p.x : 0.0;
            color=radius>1.0 ? vec4(0) : sample_repeat(vec2(angle,radius),false);
        }
    } else if (op==61) {
        vec3 h=mat3(surface[0].xyz,surface[1].xyz,surface[2].xyz)*vec3(uv,1);
        vec2 point=h.xy/max(h.z,1e-6);
        if (h.z<=1e-6 || any(lessThan(point,vec2(0))) || any(greaterThan(point,vec2(1)))) {
            color=p;
        } else if (mode==1) {
            ivec2 size=textureSize(a,0);
            color=texelFetch(a,min(ivec2(point*vec2(size)),size-1),0);
        } else {
            color=texture(a,point);
        }
    } else if (op==62) {
        color=stamp_scatter();
    } else if (op==63) {
        color=scatter_mask();
    } else if (op==64) {
        vec4 src=texture(a,uv);
        vec3 chroma=src.rgb-luminance(src.rgb);
        vec3 excursion=abs(chroma);
        float span=max(excursion.r,max(excursion.g,excursion.b));
        color=vec4(0.5+chroma*(0.5/max(0.5,span)),src.a);
    } else if (op==65) {
        color=hdr_viewer();
    } else if (op==66) {
        color=cross_section();
    } else if (op==67) {
        color=extend_shape();
    } else if (op==68) {
        color=curvature_smooth();
    } else if (op==69) {
        color=normal_tool();
    } else if (op==70) {
        color=integrate_normals();
    } else if (op==71) {
        color=diffusion();
    } else if (op==72) {
        color=reaction_diffusion();
    } else if (op==73) {
        color=color_match();
    } else if (op==74) {
        color=symmetry();
    } else if (op==75) {
        color=project_baked_maps();
    } else if (op==76) {
        color=vec4(vec3(directional_noise()),1);
    } else if (op==77) {
        color=mapped_transform();
    } else if (op==78) {
        color=color_temperature();
    } else if (op==79) {
        color=vec4(vec3(baked_mask()),1);
    } else if (op==80) {
        color=material_maps();
    } else if (op==81) {
        color=material_calibration();
    } else if (op==82) {
        color=cellular_pattern();
    } else if (op==83) {
        color=fxaa();
    } else if (op==84) {
        color=vec4(vec3(curvature_mask()),1);
    } else if (op==85) {
        color=vec4(vec3(deposition_mask()),1);
    } else if (op==86) {
        color=crop_maps();
    } else if (op==87) {
        color=vec4(vec3(polygon_slices()),1);
    } else if (op==88) {
        color=spec_gloss();
    } else if (op==89) {
        color=vec4(vec3(waveform()),1);
    } else if (op==90) {
        color=vec4(vec3(blue_noise()),1);
    } else if (op==91) {
        color=vec4(vec3(plasma()),1);
    } else if (op==92) {
        color=hald_clut();
    } else if (op==93) {
        vec4 base=texture(a,uv);
        if (has_mask==0 || p.x<=0.0) { color=base; return; }
        vec4 ao=texture(b,uv);
        float visibility=mix(1.0,clamp(luminance(ao.rgb),0.0,1.0),clamp(ao.a,0.0,1.0));
        float gain=1.0/max(visibility,1.0/p.y);
        vec3 corrected=base.rgb*mix(1.0,gain,p.x);
        if (p.z!=0.0 && gain>1.0) {
            float gray=luminance(corrected);
            corrected=max(vec3(0),mix(vec3(gray),corrected,1.0+p.x*p.z*(1.0-visibility)));
        }
        color=vec4(corrected,base.a);
    } else if (op==94) {
        ivec2 at=ivec2(gl_FragCoord.xy)-ivec2(p.xy);
        float mask=0.0;
        if (all(greaterThanEqual(at,ivec2(0))) && all(lessThan(at,textureSize(a,0)))) {
            float sd=signed_distance_at(at);
            mask=p.z>0.0 ? 1.0-smoothstep(0.0,p.z,-sd) : step(0.0,sd);
        }
        color=vec4(vec3(mask),1.0);
    } else if (op==95) {
        vec4 src=texture(a,uv);
        float coarse=luminance(texture(b,uv).rgb);
        float detail=0.5+0.5*(luminance(src.rgb)-coarse);
        color=vec4(vec3(mode==0 ? coarse : detail),src.a);
    } else if (op==96) {
        vec4 src=texture(a,uv);
        if (p.x<=0.0 || src.a<=0.0) { color=src; return; }
        float coarse=luminance(texture(b,uv).rgb);
        float correction=mode==0 ? p.y-coarse : coarse-luminance(src.rgb);
        color=vec4(max(vec3(0.0),src.rgb+correction*p.x),src.a);
    } else if (op==97) {
        color=mosaic_warp();
    } else if (op==98) {
        color=vec4(vec3(height_shadow_visibility()),1.0);
    } else if (op==99) {
        color=height_ambient_visibility();
    } else if (op==100) {
        color=vec4(vec3(fiber_strands()),1.0);
    } else if (op==101) {
        color=vec4(vec3(hex_cells()),1.0);
    } else if (op==102) {
        color=vec4(vec3(arc_pavement()),1.0);
    } else if (op==103) {
        color=vec4(vec3(mesh_blocks()),1.0);
    } else if (op==47) {
        color=shape_effect();
    } else if (op==48) {
        color=radial_blur();
    } else if (op==49) {
        color=height_blend();
    } else if (op==50) {
        color=multi_directional_warp();
    } else if (op==51) {
        color=gradient_map();
    } else if (op>=44 && op<=46) {
        color=volume_texture();
    } else if (op==42) {
        if (mode==4) color=mapped_shape();
        else {
            float value=0.0;
            if (mode==0) {
                vec2 d=(fract(uv*p.xy)-0.5)/p.zw;
                value=exp(-0.5*dot(d,d));
            } else if (mode==1) value=scratch_field();
            else if (mode==2) value=starburst_field();
            else value=crystal_field();
            color=vec4(vec3(value),1);
        }
    } else if (op==43) {
        color=vec4(tiled_pattern(),1);
    } else if (op==40) {
        color=texture_extrema();
    } else if (op==41) {
        color=mask_distance_field();
    } else if (op==35) {
        vec4 src=texture(a,uv);
        vec3 detail=src.rgb-texture(b,uv).rgb;
        float lum=luminance(detail);
        vec3 rgb=mode==0 ? vec3(0.5)+detail*p.x
            : (mode==1 ? vec3(0.5+lum*p.x) : src.rgb+(0.5-luminance(src.rgb)+lum*p.x));
        color=vec4(clamp(rgb,0.0,1.0),src.a);
    } else if (op==36) {
        color=emboss_curvature();
    } else if (op==37) {
        color=slope_blur();
    } else if (op==38) {
        color=mapped_blur();
    } else if (op==39) {
        color=directional_warp();
    } else if (op==34) {
        color=tonal_adjust();
    } else if (op==32) {
        if (mode==5) {
            float alpha=has_mask!=0 ? scalar_sample(opacity_tex) : 1.0;
            color=vec4(scalar_sample(a),scalar_sample(b),scalar_sample(mask_tex),alpha);
        } else {
            vec4 src=texture(a,uv);
            if (mode==6) color=vec4(clamp(vec3(dot(src.rgb,p.xyz),dot(src.rgb,q.xyz),dot(src.rgb,surface[0].xyz)),0.0,1.0),src.a);
            else if (mode==4) color=vec4(src.rgb,1);
            else color=vec4(vec3(src[mode]),1);
        }
    } else if (op==33) {
        vec3 base=tangent_map(a), detail=tangent_map(b);
        vec3 z=vec3(0,0,1), result;
        float strength=has_mask!=0 ? p.x*scalar_sample(mask_tex) : p.x;
        if (mode==1) result=normal_or(mix(base,detail,strength),z);
        else {
            detail=normal_or(mix(z,detail,strength),z);
            result=reorient_normal(base,detail);
        }
        color=vec4(result*0.5+0.5,1);
    } else if (op==29) {
        float v=0.0, period=p.x;
        if (mode==3) v=0.5+p.z*periodic_noise(uv*period,period,2);
        else {
            float total=0.0, weight=1.0;
            vec2 offset=fract(q.yz);
            vec2 pos=any(notEqual(offset,vec2(0))) ? fract(uv+offset) : uv;
            for (int i=0;i<int(p.z);++i) {
                vec2 sample_point=pos*period;
                if (q.w>0.0) {
                    float phase=6.28318530718*fract(surface[0].x)+2.39996323*float(i);
                    vec2 axis=surface[0].zw, cross_axis=vec2(-axis.y,axis.x);
                    sample_point+=q.w*(axis*cos(phase)+cross_axis*((1.0-surface[0].y)*sin(phase)));
                }
                int basis=mode==0 ? 0 : (mode==4 ? 2 : 1);
                float n=periodic_noise(sample_point,period,basis);
                if (mode==1) n=smoothstep(-0.48,0.48,n);
                if (mode==2) n=pow(clamp(1.0-2.0*abs(n),0.0,1.0),2.0);
                if (mode==4) n=smoothstep(0.0,1.1,abs(n));
                if (mode==5) n=clamp(2.7*abs(n),0.0,1.0);
                v+=weight*n;
                total+=weight;
                weight*=p.w;
                period*=q.x;
            }
            v/=total;
        }
        color=vec4(vec3(clamp(v,0.0,1.0)),1);
    } else if (op==30) {
        vec2 point=uv*p.x, cell=floor(point);
        float v=0.0, aa=max(0.5*max(fwidth(point.x),fwidth(point.y)),0.000001);
        for (int y=-1;y<=1;++y) for (int x=-1;x<=1;++x) {
            vec2 tile=cell+vec2(x,y), key=mod(tile,p.x);
            vec2 shift=vec2(random_at(key),random_at(key+vec2(31,73)))-0.5;
            vec2 d=abs(point-(tile+0.5+p.w*shift));
            float dist=mode==1 ? d.x+d.y : (mode==2 ? max(d.x,d.y) : length(d));
            float opacity=1.0-smoothstep(p.z-aa,p.z+aa,dist);
            if (mode==3) {
                float t=dist/p.z;
                opacity=max(0.0,exp(-4.0*t*t)-exp(-4.0))/(1.0-exp(-4.0));
            }
            v=max(v,opacity*(1.0-q.x*random_at(key+vec2(123,313))));
        }
        color=vec4(vec3(v),1);
    } else if (op==31) {
        float v=0.0;
        if (mode==0) {
            float phase=dot(uv-0.5,p.xy)*p.z+q.x;
            float dist=abs(fract(phase+0.5)-0.5);
            float aa=max(0.5*fwidth(phase),0.000001);
            v=p.w<=0.0 ? 0.0 : (p.w>=1.0 ? 1.0 : 1.0-smoothstep(0.5*p.w-aa,0.5*p.w+aa,dist));
        } else if (mode==1) {
            vec2 weave_uv=q.x>0.5 ? diagonal_lattice(uv) : uv;
            vec2 point=weave_uv*p.xy;
            if (q.y>0.0) {
                vec2 seed=4.0*vec2(random_at(vec2(q.z,21)),random_at(vec2(q.z,57)));
                vec2 pos=uv*4.0+seed;
                vec2 drift=vec2(periodic_noise(pos,4.0,0),periodic_noise(pos+vec2(1.35,2.27),4.0,0));
                point+=1.5*q.y*(drift-0.5);
            }
            vec2 dist=abs(fract(point)-0.5);
            vec2 aa=max(0.5*fwidth(point),vec2(0.000001));
            vec2 mask=1.0-smoothstep(vec2(0.5*p.z)-aa,vec2(0.5*p.z)+aa,dist);
            vec2 radial=2.0*dist/p.z;
            vec2 h=mask*mix(vec2(1),0.55+0.45*sqrt(max(vec2(0),1.0-radial*radial)),p.w);
            float cross_fade=p.w*0.27;
            v=mod(floor(point.x)+floor(point.y),2.0)<1.0
                ? max(h.x,h.y*(1.0-cross_fade*mask.x))
                : max(h.y,h.x*(1.0-cross_fade*mask.y));
        } else if (mode==2) {
            vec2 grid=vec2(uv.x*p.x-0.5*uv.y*p.y,uv.y*p.y);
            vec3 lattice=vec3(grid,grid.x+grid.y);
            vec3 dist=abs(fract(lattice+0.5)-0.5);
            vec3 aa=max(0.5*fwidth(lattice),vec3(0.000001));
            vec3 m=1.0-smoothstep(vec3(p.z)-aa,vec3(p.z)+aa,dist);
            v=max(m.x,max(m.y,m.z));
        } else if (mode==3) {
            vec2 point=uv-0.5;
            float step_angle=3.14159265/p.x;
            float angle=mod(atan(point.y,point.x+0.000001)-p.w,2.0*3.14159265)/step_angle;
            float part=fract(angle)*step_angle;
            float r0=p.y, r1=p.y*p.z;
            if (mod(floor(angle),2.0)>=1.0) { r0=p.y*p.z; r1=p.y; }
            float radius=r0*r1*sin(step_angle)/(r1*sin(step_angle-part)+r0*sin(part));
            float d=length(point)-radius, aa=max(0.5*fwidth(d),0.000001);
            v=1.0-smoothstep(-aa,aa,d);
        } else {
            vec2 axis=p.zw-p.xy;
            float length2=dot(axis,axis);
            v=length2>0.0 ? clamp(dot(uv-p.xy,axis)/length2,0.0,1.0) : 0.0;
            if (q.y>1.0 && (q.x>0.5 || v<1.0)) v=fract(v*q.y);
            if (q.x>0.5) {
                if (q.z==0.5) v=1.0-abs(2.0*v-1.0);
                else v=v<q.z ? v/q.z : (1.0-v)/(1.0-q.z);
                if (q.x>1.5) v=sin(1.57079632679*v);
            }
        }
        color=vec4(vec3(v),1);
    } else if (op==12) {
        float dist=shape_distance(uv-p.zw,0.5*p.xy);
        float edge=max(max(q.y,0.5*fwidth(dist)),0.000001);
        color=vec4(vec3(1.0-smoothstep(-edge,edge,dist)),1.0);
    } else if (op==13) {
        vec2 point=uv-0.5-p.xy;
        vec2 sample_uv=mat2(q.y,-q.x,q.x,q.y)*point/p.zw+0.5;
        bool repeat_map=q.w>0.5;
        if (!repeat_map && (any(lessThan(sample_uv,vec2(0))) || any(greaterThan(sample_uv,vec2(1))))) {
            color=vec4(0);
        } else {
            color=repeat_map ? sample_repeat(sample_uv,true) : texture(a,sample_uv);
            if (mode==1) {
                vec3 flip=normal_convention(q.z), n=decoded_normal(color.rgb)*flip;
                n.xy=mat2(q.y,q.x,-q.x,q.y)*(n.xy/p.zw);
                color.rgb=0.5+0.5*normalize(n)*flip;
            }
        }
    } else if (op==0) {
        vec2 half_size=p.xy*0.5;
        float r=min(q.x,min(half_size.x,half_size.y));
        vec2 d=abs(uv-p.zw)-half_size+r;
        float dist=length(max(d,0.0))+min(max(d.x,d.y),0.0)-r;
        color=vec4(surface[0].rgb,surface[0].a*(1.0-smoothstep(-max(q.y,0.001),max(q.y,0.001),dist)));
    } else if (op==1) {
        vec2 d=(uv-p.yz)/p.x;
        float z=sqrt(max(0.0,1.0-dot(d,d)));
        vec3 n=normalize(vec3(d,max(z,0.0001)*p.w));
        vec3 light=normalize(vec3(cos(q.x),sin(q.x),1));
        float shade=mix(z,0.18+0.82*max(dot(n,light),0.0),q.y);
        color=vec4(vec3(shade),1.0-smoothstep(0.994,1.006,length(d)));
    } else if (op==2) {
        color=p;
    } else if (op==18) {
        vec2 cells=uv*p.xy;
        vec2 local=fract(cells);
        vec2 side=1.0-2.0*mod(floor(cells),2.0);
        vec2 fade=smoothstep(vec2(0),max(0.5*fwidth(cells),vec2(0.000001)),min(local,1.0-local));
        float t=0.5-0.5*side.x*side.y*fade.x*fade.y;
        vec4 c0=surface[0], c1=surface[1];
        float alpha=mix(c0.a,c1.a,t);
        vec3 premul=mix(c0.rgb*c0.a,c1.rgb*c1.a,t);
        color=vec4(alpha>0.0 ? premul/alpha : vec3(0),alpha);
    } else if (op==19) {
        vec2 cells=uv*p.xy;
        vec2 aa=max(0.5*fwidth(cells),vec2(0.000001));
        if (mode==0) cells.x+=0.5*mod(floor(cells.y),2.0);
        vec2 local=fract(cells);
        vec2 dist=min(local,1.0-local)-0.5*p.z;
        vec2 face=smoothstep(-aa,max(vec2(p.w),aa),dist);
        float v=p.z==0.0 && p.w==0.0 ? 1.0 : min(face.x,face.y);
        color=vec4(vec3(v),1);
    } else if (op==20) {
        float v=clamp(0.5+(dot(uv-0.5,p.xy)-p.w)/p.z,0.0,1.0);
        color=vec4(vec3(v),1);
    } else if (op==21) {
        vec2 delta=uv-p.xy;
        float dist=length(delta);
        float v=1.0-clamp(dist/p.z,0.0,1.0);
        if (mode==1) {
            float turns=delta.x==0.0 ? 0.25*sign(delta.y) : atan(delta.y,delta.x)/6.2831853;
            v=dist>0.0 ? fract(turns-q.x) : 0.0;
        }
        color=vec4(vec3(pow(v,p.w)),1);
    } else if (op==22) {
        vec4 src=texture(a,uv);
        color=vec4(src.a>0.0 ? mix(src.rgb,1.0-src.rgb,p.x) : src.rgb,src.a);
    } else if (op==23) {
        vec4 src=texture(a,uv);
        float lo=min(src.r,min(src.g,src.b)), hi=max(src.r,max(src.g,src.b));
        float value=luminance(src.rgb);
        if (mode==1) value=0.5*(lo+hi);
        if (mode==2) value=(src.r+src.g+src.b)/3.0;
        if (mode==3) value=hi;
        if (mode==4) value=lo;
        color=vec4(vec3(value),src.a);
    } else if (op==24) {
        vec2 t=p.x/vec2(textureSize(a,0));
        float v=clamp(0.25*p.y*length(sobel(t)),0.0,1.0);
        color=vec4(vec3(v),texture(a,uv).a);
    } else if (op==25) {
        vec2 t=p.x/vec2(textureSize(a,0));
        vec2 x=vec2(t.x,0), y=vec2(0,t.y);
        vec4 src=texture(a,uv);
        vec4 l=texture(a,uv-x), r=texture(a,uv+x);
        vec4 d=texture(a,uv-y), u=texture(a,uv+y);
        float weight=l.a+r.a+d.a+u.a;
        vec3 mean=weight>0.0 ? (l.rgb*l.a+r.rgb*r.a+d.rgb*d.a+u.rgb*u.a)/weight : src.rgb;
        color=vec4(clamp(src.rgb+p.y*(src.rgb-mean),0.0,1.0),src.a);
    } else if (op==26) {
        vec4 src=texture(a,uv);
        vec3 rgb=src.rgb;
        if (mode==0) rgb=clamp(rgb,min(p.x,p.y),max(p.x,p.y));
        else if (mode==1) rgb=pow(max(rgb,vec3(0)),vec3(p.x));
        else if (mode==2) rgb=floor(clamp(rgb,0.0,1.0)*p.x+0.5)/p.x;
        else if (mode==3) rgb=linear_rgb(rgb);
        else if (mode==4) rgb=srgb(rgb);
        else if (mode==5) rgb*=src.a;
        else if (mode==6) rgb=src.a>0.0 ? rgb/src.a : vec3(0);
        else if (mode==7) rgb=clamp((rgb-0.5)*p.x+0.5+p.y,0.0,1.0);
        color=vec4(rgb,src.a);
    } else if (op==27) {
        color=texture(a,uv);
        if (mode==1 && has_mask!=0) {
            vec4 mask=texture(b,uv);
            color.a=clamp(luminance(mask.rgb)*mask.a,0.0,1.0);
        } else if (mode>=2) {
            vec3 n=2.0*color.rgb-1.0;
            if (mode==2) n=normal_or(n,vec3(0,0,1));
            if (mode==3 || mode==5) n.x=-n.x;
            if (mode==4 || mode==5) n.y=-n.y;
            color.rgb=0.5+0.5*n;
        }
    } else if (op==28) {
        vec2 pos=uv;
        if (mode==0) pos.x=min(uv.x,1.0-uv.x);
        else if (mode==1) pos.x=max(uv.x,1.0-uv.x);
        else if (mode==2) pos.y=min(uv.y,1.0-uv.y);
        else if (mode==3) pos.y=max(uv.y,1.0-uv.y);
        else {
            vec2 d=uv-p.xy;
            float angle=-p.w*(1.0-smoothstep(0.0,p.z,length(d)));
            float s=sin(angle), c=cos(angle);
            pos=p.xy+mat2(c,s,-s,c)*d;
        }
        color=any(lessThan(pos,vec2(0))) || any(greaterThan(pos,vec2(1))) ? vec4(0) : texture(a,pos);
    } else if (op==3) {
        vec4 src=texture(a,uv);
        float v=luminance(src.rgb)*src.a;
        float level=p.y>0.0 ? smoothstep(p.x-p.y,p.x+p.y,v) : step(p.x,v);
        color=vec4(vec3(level),src.a);
    } else if (op==4) {
        vec4 top=texture(b,uv), base=texture(a,uv);
        float t=top.a*p.x, s=base.a;
        if (mode==14) t=float(random_at(floor(gl_FragCoord.xy)+p.z*vec2(1531,277))<t);
        float alpha=t+s*(1.0-t);
        vec3 pm=s*(1.0-t)*base.rgb + t*((1.0-s)*top.rgb+s*blend_rgb(base.rgb,top.rgb));
        color=vec4(alpha>0.0 ? pm/alpha : vec3(0),alpha);
    } else if (op==5) {
        if (mode==6) {
            color=vec4(vec3(random_at(floor(uv*p.w*p.x/8.0))),1);
            return;
        }
        float w=1.0, v=0.0, sum=0.0;
        vec2 point=uv*p.x+7.19;
        for (int i=0; i<int(p.z+0.5); ++i) {
            v+=w*noise_at(point); sum+=w; w*=0.5; point=point*2.0+37.2;
        }
        color=vec4(vec3(clamp(v/sum,0.0,1.0)),1);
    } else if (op==6) {
        float total=0.0;
        vec4 sum=vec4(0);
        int radius=int(p.x+0.5);
        for (int i=-radius; i<=radius; ++i) {
            float d=float(i)/max(p.x/2.5,0.5);
            float w=mode==1 ? exp(-0.5*d*d) : 1.0;
            vec4 s=texture(a,uv+float(i)*p.yz/vec2(textureSize(a,0)));
            sum+=w*vec4(s.rgb*s.a,s.a); total+=w;
        }
        color=vec4(sum.a>0.0 ? sum.rgb/sum.a : vec3(0),sum.a/total);
    } else if (op==7) {
        vec4 x=texture(a,uv), y=texture(b,uv);
        vec4 mask=texture(mask_tex,uv);
        float t=has_mask!=0 ? clamp(luminance(mask.rgb)*mask.a,0.0,1.0) : p.x;
        vec3 c=mix(x.rgb,y.rgb,t);
        if (mode==1) c=linear_rgb(mix(srgb(x.rgb),srgb(y.rgb),t));
        if (mode==2) c=from_oklab(mix(oklab(x.rgb),oklab(y.rgb),t));
        if (mode==3) {
            vec3 l=hsv(x.rgb), r=hsv(y.rgb);
            if (l.y<0.00001) l.x=r.x;
            if (r.y<0.00001) r.x=l.x;
            vec3 h=mix(l,r,t);
            h.x=l.x+t*(fract(r.x-l.x+0.5)-0.5);
            c=from_hsv(h);
        }
        color=vec4(c,mix(x.a,y.a,t));
    } else if (op==9) {
        vec2 sample_uv=uv;
        vec2 dimensions=vec2(textureSize(a,0));
        if (mode==1) {
            vec2 crop=min(vec2(1),dimensions.yx/dimensions);
            sample_uv=uv*crop+(1.0-crop)*p.xy;
        } else if (mode==2) {
            vec2 extent=dimensions/max(dimensions.x,dimensions.y);
            sample_uv=(uv-0.5)/extent+0.5;
            if (any(lessThan(sample_uv,vec2(0))) || any(greaterThan(sample_uv,vec2(1)))) {
                color=vec4(0,0,0,1);
                return;
            }
        }
        vec4 tex=texture(a,sample_uv);
        color=vec4(p.z>0.5 ? tex.rgb : linear_rgb(tex.rgb),tex.a);
    } else if (op==14) {
        float wave=0.5+0.5*sin(6.2831853*p.x*dot(uv-0.5,p.yz));
        color=vec4(vec3(wave),1);
    } else if (op==15) {
        vec2 t=1.0/vec2(textureSize(a,0));
        vec2 x=vec2(t.x,0), y=vec2(0,t.y);
        float du=luminance(texture(a,uv+x).rgb)-luminance(texture(a,uv-x).rgb);
        float dv=luminance(texture(a,uv+y).rgb)-luminance(texture(a,uv-y).rgb);
        // The fullscreen pass uses bottom-left UVs; do not flip green for PNG scanline order.
        vec2 gradient=0.5*vec2(du,dv)/t;
        vec3 n=normalize(vec3(-p.x*gradient,1));
        color=vec4(0.5+0.5*n,texture(a,uv).a);
    } else if (op==17) {
        vec2 texel=1.0/vec2(textureSize(a,0));
        float height=luminance(texture(a,uv).rgb);
        float blocked=0.0;
        for (int i=0;i<8;++i) {
            float angle=0.7853981634*float(i);
            vec2 ray=vec2(cos(angle),sin(angle))*texel;
            float horizon=0.0;
            for (int j=1;j<=8;++j) {
                float f=float(j)/8.0;
                vec2 offset=ray*mix(1.0,p.x,f*f);
                float rise=luminance(texture(a,uv+offset).rgb)-height-p.w;
                horizon=max(horizon,rise*p.y/max(length(offset),0.000001));
            }
            blocked+=horizon*inversesqrt(1.0+horizon*horizon);
        }
        color=vec4(vec3(1.0-clamp(p.z*blocked/8.0,0.0,1.0)),1);
    } else if (op==16) {
        vec4 u=texture(b,uv), v=texture(mask_tex,uv);
        vec2 offset=vec2((2.0*luminance(u.rgb)-1.0)*u.a,(2.0*luminance(v.rgb)-1.0)*v.a);
        color=texture(a,uv+offset*p.xy);
    } else if (op==10) {
        vec2 xy=(uv*2.0-1.0)/(mode==1 ? 0.88 : 1.0);
        float radius2=dot(xy,xy);
        if (mode==1 && radius2>=1.0) {
            color=vec4(0);
            return;
        }
        vec3 swatch=normalize(vec3(xy,sqrt(max(0.0,1.0-radius2))));
        vec2 sample_uv=uv;
        if (mode==1) {
            sample_uv=vec2(0.5+atan(swatch.x,swatch.z)/6.2831853,
                0.5+asin(clamp(swatch.y,-1.0,1.0))/3.14159265);
        }
        vec4 base=surface[0], spec=surface[1], coat=surface[3], emit=surface[4], fuzz=surface[5], trans=surface[6], subs=surface[7];
        vec4 data=surface[2];
        if ((channels&1)!=0) base.rgb=texture(a,sample_uv).rgb;
        if ((channels&2)!=0) spec.a=luminance(texture(b,sample_uv).rgb);
        if ((channels&4)!=0) data.x=luminance(texture(mask_tex,sample_uv).rgb);
        if ((channels&8)!=0) {
            vec4 opacity=texture(opacity_tex,sample_uv);
            base.a=luminance(opacity.rgb)*opacity.a;
        }
        if ((channels&16)!=0) emit.rgb=texture(emission_tex,sample_uv).rgb;
        vec3 n=normal_or(surface[8].xyz,swatch);
        vec3 cn=normal_or(surface[9].xyz,swatch);
        vec3 light=normalize(vec3(-0.45,0.65,0.9));
        vec3 h=normalize(light+vec3(0,0,1));
        float nl=max(dot(n,light),0.0), nv=max(n.z,0.001), nh=max(dot(n,h),0.0);
        float rough=max(spec.a*spec.a,0.04);
        float rr=rough*rough;
        float d=rr/(3.141593*pow(1.0+nh*nh*(rr-1.0),2.0));
        if (surface[8].w>0.0) {
            float aspect=sqrt(1.0-0.9*surface[8].w);
            vec2 axes=vec2(rough/aspect,rough*aspect);
            vec2 ht=half_tangent(n,h,surface[10].xyz)/axes;
            d=1.0/(3.141593*rr*pow(max(dot(ht,ht)+nh*nh,0.00001),2.0));
        }
        float k=pow(rough+1.0,2.0)*0.125;
        float g=nl/(nl*(1.0-k)+k)*nv/(nv*(1.0-k)+k);
        float f0=pow((data.z-1.0)/(data.z+1.0),2.0)*data.y;
        vec3 f=mix(f0*spec.rgb,base.rgb,data.x);
        f=f+(1.0-f)*pow(1.0-max(dot(light,h),0.0),5.0);
        vec3 diffuse=mix(base.rgb,subs.rgb,subs.a)*(1.0-data.x)*(1.0-trans.a)*(1.0-f);
        vec3 rgb=data.w*(diffuse*mix(0.2+0.8*nl,0.35+0.65*nl,p.w)+f*d*g/(4.0*nv));
        float cnh=max(dot(cn,h),0.0);
        float coat_highlight=pow(cnh,mix(150.0,4.0,q.x));
        if (surface[9].w>0.0) {
            vec2 ht=half_tangent(cn,h,surface[11].xyz);
            float a=surface[9].w*0.9;
            coat_highlight=pow(cnh,mix(150.0,4.0,q.x)*(1.0-a))
                * exp(-mix(150.0,4.0,q.x)*a*ht.y*ht.y);
        }
        rgb=mix(rgb,rgb*coat.rgb,coat.a*q.z)+coat.a*q.y*coat_highlight;
        rgb+=trans.rgb*trans.a*(0.18+0.18*nv)+fuzz.rgb*fuzz.a*pow(1.0-nv,mix(5.0,1.0,q.w))*0.5;
        rgb=mix(rgb,rgb*(0.6+0.4*cos(vec3(0,2.1,4.2)+p.y*p.z*9.0*nv)),p.x);
        color=vec4(rgb+emit.rgb*emit.a,base.a*(mode==1 ? 1.0-smoothstep(0.98,1.0,radius2) : 1.0));
    } else if (op==11) {
        vec2 px=floor(uv*24.0);
        bool body=length(px-vec2(10,9))<6.2 || (px.x>=11.0 && px.x<=14.0 && px.y>=13.0 && px.y<=16.0);
        bool fuse=(px.y==17.0 && px.x>=13.0 && px.x<=16.0) || (px.x==16.0 && px.y>=17.0 && px.y<=19.0);
        bool spark=abs(px.x-18.0)+abs(px.y-20.0)<3.0;
        vec3 bg=mix(vec3(0.21,0.11,0.14),vec3(0.32,0.15,0.2),mod(floor(px.x/3.0)+floor(px.y/3.0),2.0));
        color=vec4(spark ? vec3(1,0.62,0.15) : (fuse ? vec3(0.9,0.7,0.48) :
             (body ? (px.x==7.0 && px.y>=8.0 && px.y<=11.0 ? vec3(0.65,0.69,0.75) : vec3(0.035,0.04,0.065)) : bg)),1);
    } else {
        float stripe=step(0.5,fract(12.0*(uv.x+uv.y)));
        color=vec4(mix(vec3(0.14,0.01,0.13),vec3(1,0.02,0.55),stripe),1);
    }
}
