const __vite__mapDeps=(i,m=__vite__mapDeps,d=(m.f||(m.f=["./drawn-DzNE59Mx.js","./object-BV0wWhOR.js","./solid-CRoHUv34.js","./guard-EAeKdWEO.js","./CustomMaterial--kRUyG68.js","./effects-BJn7Lq_D.js","./values-bxriiyF4.js","./mesh-BHvat6PD.js","./states-c7aKc8x0.js","./Animation-UC5tiMbe.js","./jobs-DOLERfx6.js","./scene-Cf-bhmxs.js","./paint-BTBOtUpy.js"])))=>i.map(i=>d[i]);
import{B as e,Et as t,H as n,Ht as r,S as i,Ut as a,V as o,W as s,Yt as c,jt as l,st as u,tt as d}from"./object-BV0wWhOR.js";import{c as f,o as p,r as m,s as h}from"./values-bxriiyF4.js";import{n as g}from"./compute-CeMKQyBH.js";import{t as _}from"./Item-7j3fQ9yk.js";import{A as v,D as y,E as b,O as x,S as ee,_ as S,a as C,b as w,f as T,g as te,h as ne,i as E,k as D,m as O,o as re,p as ie,r as ae,s as k,t as oe,u as se,x as A,y as ce}from"./mesh-BHvat6PD.js";import{C as le,b as ue,h as de,v as fe,w as pe,x as me,y as he}from"./scene-Cf-bhmxs.js";import{a as ge,b as _e}from"./guard-EAeKdWEO.js";import{d as ve,f as ye,p as be,u as xe}from"./effects-BJn7Lq_D.js";import{Dt as Se,Jt as Ce,Zt as we,j as Te,k as Ee,sn as De}from"./solid-CRoHUv34.js";import{n as Oe}from"./wasm-check-D1hVEddL.js";import{t as j}from"./preload-helper-DclECHGd.js";import{t as ke}from"./CustomMaterial--kRUyG68.js";var M=new Float32Array,Ae=[0,0,0];function je(e,t,n,r,i,a,o){let s=w(n,r,Ae,i);e.set([s[0],s[4],s[8],s[12],s[1],s[5],s[9],s[13],s[2],s[6],s[10],s[14],...ue(a),...o],t*20)}var Me=e=>[Number(e?.x)||0,Number(e?.y)||0,Number(e?.z)||0],Ne=e=>[...Me(e),Number(e?.w)||0];function Pe(e,t){return[0,1,2].map(n=>[e[t+n],e[t+4+n],e[t+8+n]])}var Fe=e(`Instancing`,E,{properties:{instanceCountOverride:-1,hasTransparency:!1,depthSortingEnabled:!1,shadowBoundsMinimum:new h(1,1,1),shadowBoundsMaximum:new h(-1,-1,-1)},signals:[`instanceTableChanged`,`instanceNodeDirty`],methods:{instancePosition(e){let t=this.$entry(e);if(t<0)return new h(0,0,0);let n=this.$data();return new h(n[t+3],n[t+7],n[t+11])},instanceScale(e){let t=this.$entry(e);return t<0?new h(0,0,0):v(Pe(this.$data(),t).map(([e,t,n])=>Math.hypot(e,t,n)))},instanceRotation(e){let t=this.$entry(e);if(t<0)return new m(1,0,0,0);let[n,r,i]=Pe(this.$data(),t).map(S);return ee(y([...n,0,...r,0,...i,0,0,0,0,1]))},instanceColor(e){let t=this.$entry(e);if(t<0)return r(``);let n=this.$data();return c(n[t+12],n[t+13],n[t+14],n[t+15])},instanceCustomData(e){let t=this.$entry(e);if(t<0)return new f(0,0,0,0);let n=this.$data();return new f(n[t+16],n[t+17],n[t+18],n[t+19])},$entry(e){let t=Math.trunc(Number(e))*20;return t>=0&&t<this.$data().length?t:-1}},setup(e){let t=M;e.$data=re(e,()=>{let n=e.$made?.()??M;return(n.length!==t.length||n.some((e,n)=>e!==t[n]))&&(t=n),t}),e.$count=()=>{let t=e.$data().length/20,n=e.instanceCountOverride;return n>=0?Math.min(n,t):t},e.$table=()=>({data:e.$data(),count:e.$count(),sheer:!!e.hasTransparency,sorted:!!e.depthSortingEnabled}),n(()=>e.$data(),()=>void e.instanceTableChanged())}}),Ie=e(`InstanceListEntry`,E,{properties:{position:new h(0,0,0),scale:new h(1,1,1),eulerRotation:new h(0,0,0),rotation:new m(1,0,0,0),color:`#ffffff`,customData:new f(0,0,0,0)},resolve:{color:a},setup(e,t){e.$instance=!0;let[n,r]=_e(!(`rotation`in t)||`eulerRotation`in t,e.$owner);e.$angled=r,e.$turn=()=>{if(n())return se(...Me(e.eulerRotation));let{scalar:t,x:r,y:i,z:a}=e.rotation;return[t,r,i,a]}}});for(let[e,t]of[[`eulerRotation`,!0],[`rotation`,!1]]){let{get:n,set:r}=Object.getOwnPropertyDescriptor(Ie.proto,e);Object.defineProperty(Ie.proto,e,{get:n,set(e){this.$angled(t),r.call(this,e)},enumerable:!0,configurable:!0})}var Le=e=>e==null?[]:Array.isArray(e)?e:[e],Re=e(`InstanceList`,Fe,{properties:{instances:void 0,instanceCount:o(e=>e.$instances().length)},setup(e){e.$instances=()=>{e.$track();let t=[...e.$static??[],...e.$extra??[]];return[...t,...Le(e.instances).filter(e=>!t.includes(e))].filter(e=>e?.$instance)},e.$made=()=>{let t=e.$instances(),n=new Float32Array(t.length*20);return t.forEach((e,t)=>{je(n,t,Me(e.position),Me(e.scale),e.$turn(),e.color,Ne(e.customData))}),n}}});function ze(e){let t=new DataView(e);if(e.byteLength<20||t.getUint32(0,!0)!==1380545617)return{error:`is not a table of instances`};if(t.getUint16(4,!0)>1)return{error:`is of version ${t.getUint16(4,!0)}, which is too new`};let n=t.getUint32(8,!0),r=t.getUint32(12,!0),i=t.getUint32(16,!0);return n!==80||e.byteLength!==20+i*n?{error:`is not as long as it says`}:new Float32Array(e.slice(r,r+i*n))}var Be=new TextDecoder;function Ve(e){let t=new DOMParser().parseFromString(Be.decode(e),`application/xml`).documentElement;if(t?.localName!==`InstanceTable`)return{error:`has no InstanceTable`};let n=[...t.children].filter(e=>e.localName===`Instance`),r=new Float32Array(n.length*20);return n.forEach((e,t)=>{let n=(t,n,r)=>{let i=e.getAttribute(t);if(i===null)return r;let a=i.trim().split(/\s+/).map(Number);return Array.from({length:n},(e,t)=>a[t]||0)},i=n(`quaternion`,4,null),a=i?[i[3],i[0],i[1],i[2]]:se(...n(`eulerRotation`,3,Ae));je(r,t,n(`position`,3,Ae),n(`scale`,3,[1,1,1]),a,e.getAttribute(`color`)??`#ffffff`,n(`custom`,4,[0,0,0,0]))}),r}var He=new Set,Ue=e(`FileInstancing`,Fe,{properties:{source:``,instanceCount:o(e=>e.$data().length/20)},setup(e){e.$made=()=>{let t=String(e.source??``);if(!t)return M;let n=u(t),r=he(n,`instances`,/\.bin$/.test(new URL(n,location.href).pathname)?ze:Ve).state();return r?.error?(He.has(n)||console.warn(`FileInstancing: ${n}: ${r.error}`),He.add(n),M):r??M}}}),We=2**-23,Ge=2**-126,Ke=34028234663852886e22,qe=new WeakMap;function Je(e){let t=qe.get(e);return t||qe.set(e,t={at:oe(e,`attr_pos`,3),uv:oe(e,`attr_uv0`,2)??oe(e,`attr_uv1`,2)}),t}function Ye(e,t,n,r,i){let a=Ge,o=Ke;for(let s=0;s<3;s++){if(n[s]===0){if(e[s]<r[s]||e[s]>i[s])return null;continue}let[c,l]=t[s]<0?[i[s],r[s]]:[r[s],i[s]];a=Math.max((c-e[s])*n[s],a),o=Math.min((l-e[s])*n[s],o)}return o>=Math.max(a,0)?a:null}var Xe=(e,t)=>[e[1]*t[2]-e[2]*t[1],e[2]*t[0]-e[0]*t[2],e[0]*t[1]-e[1]*t[0]],Ze=(e,t)=>e[0]*t[0]+e[1]*t[1]+e[2]*t[2];function Qe(e,{count:t,offset:n},r,i){let{at:a,uv:o}=Je(e),{indices:s}=e,c=e=>{let t=(s?s[e]:e)*3;return[a[t],a[t+1],a[t+2]]},l=null;for(let e=n;e+2<n+t;e+=3){let t=c(e),n=c(e+1),a=c(e+2),o=[n[0]-t[0],n[1]-t[1],n[2]-t[2]],s=[a[0]-t[0],a[1]-t[1],a[2]-t[2]],u=Xe(i,s),d=Ze(o,u);if(!(d>We))continue;let f=[r[0]-t[0],r[1]-t[1],r[2]-t[2]],p=Ze(f,u);if(p<0||p>d)continue;let m=Xe(f,o),h=Ze(i,m);if(h<0||p+h>d)continue;let g=Ze(s,m)/d;!(g>We)||l&&g>=l.along||(l={along:g,index:e,u:p/d,v:h/d,a:t,b:n,c:a,one:o,other:s})}if(!l)return null;let{u,v:d,a:f,b:p,c:m}=l,h=1-u-d,g=e=>{let t=(s?s[e]:e)*2;return o?[o[t],o[t+1]]:[0,0]},[_,v,y]=[g(l.index),g(l.index+1),g(l.index+2)];return{local:[0,1,2].map(e=>h*f[e]+u*p[e]+d*m[e]),uv:[h*_[0]+u*v[0]+d*y[0],h*_[1]+u*v[1]+d*y[1]],normal:S(Xe(l.one,l.other))}}function $e(e,t,n,r){let i=Ye(t,n,r,e.min,e.max);if(i===null)return null;let a=[0,1,2].map(e=>t[e]+n[e]*i),{min:o,max:s}=e;return{local:a,uv:[(a[0]-o[0])/(s[0]-o[0]),(a[1]-o[1])/(s[1]-o[1])],normal:[0,0,0]}}function et(e,t,n,r,i){let a=T(n)??k,o=A(a,...r),s=S(b(a,...i,0).slice(0,3)),c=s.map(e=>Math.abs(e)<=1e-5?0:1/e),l=e.subsets.reduce((e,{min:t,max:n})=>({min:e.min.map((e,n)=>Math.min(e,t[n])),max:e.max.map((e,t)=>Math.max(e,n[t]))}));if(l.min.some((e,t)=>e>l.max[t])||Ye(o,s,c,l.min,l.max)===null)return null;let u=ne(n),d=null;for(let i of e.subsets){let a=t?Ye(o,s,c,i.min,i.max)!==null&&Qe(e,i,o,s):$e(i,o,s,c);if(!a)continue;let l=A(n,...a.local),f=Math.fround((r[0]-l[0])**2+(r[1]-l[1])**2+(r[2]-l[2])**2);(!d||f<d.distance)&&(d={...a,scene:l,distance:f,sceneNormal:x(u,...a.normal)})}return d}function tt(e,t,n){let r=[];for(let i=e.length-1;i>=0;i--){let{node:a,shape:o,exact:s,placed:c,instances:l}=e[i];if(!o.subsets.length)continue;let u=s&&o.drawMode===7,d=l?l.count:1;for(let e=0;e<d;e++){let i=et(o,u,l?nt(l,e):c,t,n);i&&r.push({...i,node:a,instance:e})}}return r.sort((e,t)=>e.distance-t.distance)}function nt({data:e,local:t,above:n},r){let i=r*20,a=[e[i],e[i+4],e[i+8],0,e[i+1],e[i+5],e[i+9],0,e[i+2],e[i+6],e[i+10],0,e[i+3],e[i+7],e[i+11],1];return O(n,O(a,t))}var rt=15,it=[0,0,0,0],at=`
uniform int u_tonemap;

vec3 toLinear(vec3 c) {
    return c * (c * (c * 0.305306011 + 0.682171111) + 0.012522878);
}

vec3 toScreen(vec3 c) {
    vec3 s1 = sqrt(c);
    vec3 s2 = sqrt(s1);
    vec3 s3 = sqrt(s2);
    return 0.585122381 * s1 + 0.783140355 * s2 - 0.368262736 * s3;
}

vec3 filmic(vec3 c) {
    return ((c * (0.15 * c + 0.05) + 0.004) / (c * (0.15 * c + 0.5) + 0.06)) - 0.02 / 0.3;
}

vec3 tonemap(vec3 c) {
    if (u_tonemap == 1) return toScreen(c);
    if (u_tonemap == 2) return toScreen(clamp((c * (2.51 * c + 0.03)) / (c * (2.43 * c + 0.59) + 0.14), 0.0, 1.0));
    if (u_tonemap == 3) {
        c = max(vec3(0.0), c - vec3(0.004));
        return (c * (6.2 * c + 0.5)) / (c * (6.2 * c + 1.7) + 0.06);
    }
    if (u_tonemap == 4) return toScreen(filmic(c * 2.0) / filmic(vec3(11.2)));
    return c;
}
`,ot=`#version 300 es
layout(location = 0) in vec3 attr_pos;
layout(location = 1) in vec3 attr_norm;
layout(location = 2) in vec2 attr_uv0;
layout(location = 3) in vec4 attr_color;
layout(location = 4) in vec4 attr_joints;
layout(location = 5) in vec4 attr_weights;
layout(location = 6) in vec2 attr_uv1;
layout(location = 7) in vec3 attr_textan;
layout(location = 8) in vec3 attr_binormal;
layout(location = 9) in vec4 inst_row0;
layout(location = 10) in vec4 inst_row1;
layout(location = 11) in vec4 inst_row2;
layout(location = 12) in vec4 inst_color;
uniform mat4 u_all;
uniform mat4 u_world;
uniform mat3 u_facing;
uniform bool u_instanced;
uniform mat4 u_above;
uniform float u_point;
uniform bool u_skinned;
uniform highp sampler2D u_bones;
uniform int u_morphs;
uniform ivec4 u_morphAt;
uniform float u_morphBy[8];
uniform highp sampler2DArray u_morphed;
out vec3 v_position;
out vec3 v_normal;
out vec2 v_uv;
out vec2 v_uv1;
out vec3 v_tangent;
out vec3 v_binormal;
out vec4 v_color;

// One of the matrices of the joints: the one that moves a corner at an even
// place, the one that turns the way it faces at the odd one after it.
mat4 bone(int index) {
    int width = textureSize(u_bones, 0).x;
    int at = index * 4;
    mat4 m;
    for (int column = 0; column < 4; column++) {
        int x = (at + column) % width;
        m[column] = texelFetch(u_bones, ivec2(x, (at + column - x) / width), 0);
    }
    return m;
}

// What a layer of the targets has for this corner: the layers are as wide
// as high, a corner after a corner along the rows.
vec3 target(int layer) {
    int width = textureSize(u_morphed, 0).x;
    int x = gl_VertexID % width;
    return texelFetch(u_morphed, ivec3(x, (gl_VertexID - x) / width, layer), 0).xyz;
}

// Something of a corner, gone towards what each target has for it by as
// much as the target weighs: a target is the whole of what it has, not how
// far that is from the mesh's own, and each is gone towards from the mesh's
// own. The layer is that of the first target, and none below zero.
vec3 morphed(vec3 from, int first) {
    if (first < 0) return from;
    vec3 to = from;
    for (int index = 0; index < u_morphs; index++) to += u_morphBy[index] * (target(first + index) - from);
    return to;
}

void main() {
    vec4 position = vec4(attr_pos, 1.0);
    vec3 facing = attr_norm;
    vec3 tangent = attr_textan;
    vec3 binormal = attr_binormal;
    // A shape goes towards its targets before its joints bend it.
    if (u_morphs > 0) {
        position.xyz = morphed(position.xyz, u_morphAt.x);
        facing = morphed(facing, u_morphAt.y);
        tangent = morphed(tangent, u_morphAt.z);
        binormal = morphed(binormal, u_morphAt.w);
    }
    // A corner no joint has a hold of stays where the mesh has it.
    if (u_skinned && attr_weights != vec4(0.0)) {
        ivec4 joints = ivec4(attr_joints);
        vec4 w = attr_weights;
        mat4 moved = bone(joints.x * 2) * w.x + bone(joints.y * 2) * w.y + bone(joints.z * 2) * w.z + bone(joints.w * 2) * w.w;
        position = moved * position;
        facing = (mat3(bone(joints.x * 2 + 1)) * w.x + mat3(bone(joints.y * 2 + 1)) * w.y + mat3(bone(joints.z * 2 + 1)) * w.z + mat3(bone(joints.w * 2 + 1)) * w.w) * facing;
        tangent = mat3(moved) * tangent;
        binormal = mat3(moved) * binormal;
    }
    mat4 world = u_world;
    mat3 turn = u_facing;
    mat4 all = u_all;
    v_color = attr_color;
    // One of many drawn by a table is where its entry puts it, within
    // where the table is, and its colour is times the entry's.
    if (u_instanced) {
        world = u_above * transpose(mat4(inst_row0, inst_row1, inst_row2, vec4(0.0, 0.0, 0.0, 1.0))) * u_world;
        turn = transpose(inverse(mat3(world)));
        all = u_all * world;
        v_color *= inst_color;
    }
    v_position = (world * position).xyz;
    // The way a corner faces is made one long here, before it is spread
    // over the triangle, as Qt makes it.
    v_normal = normalize(turn * facing);
    v_tangent = mat3(world) * tangent;
    v_binormal = mat3(world) * binormal;
    v_uv = attr_uv0;
    v_uv1 = attr_uv1;
    gl_Position = all * position;
    gl_PointSize = u_point;
}
`,st=`#version 300 es
precision highp float;
const int LIGHTS = ${rt};
const float PI = 3.14159265359;
in vec3 v_position;
in vec3 v_normal;
in vec2 v_uv;
in vec2 v_uv1;
in vec3 v_tangent;
in vec3 v_binormal;
in vec4 v_color;
uniform vec4 u_color;
uniform float u_opacity;
uniform vec3 u_emissive;
uniform bool u_lit;
uniform bool u_framed;
uniform bool u_inverted;
uniform float u_bump;
uniform float u_occlusion;
uniform bool u_colors;
uniform bool u_sided;
uniform bool u_principled;
uniform bool u_solid;
uniform float u_cutoff;
// The pictures a material reads: its colour's, the way it faces, how rough
// and how much a metal it is, how much of the light reaches it, what it
// gives off, how much of it is there, and how much of a clear coat is over
// it and how rough that is. Of each: whether there is one (and with two,
// that it is in linear light), which channel of it is read and which of a
// corner's two places in a picture it is read at, and how that place is
// moved.
const int BASE = 0;
const int NORMAL = 1;
const int ROUGHNESS = 2;
const int METALNESS = 3;
const int OCCLUSION = 4;
const int EMISSIVE = 5;
const int OPACITY = 6;
const int BUMP = 7;
const int COAT = 8;
const int COAT_ROUGHNESS = 9;
const int COAT_NORMAL = 10;
const int MAPS = 11;
uniform sampler2D u_map;
uniform sampler2D u_normalMap;
uniform sampler2D u_roughnessMap;
uniform sampler2D u_metalnessMap;
uniform sampler2D u_occlusionMap;
uniform sampler2D u_emissiveMap;
uniform sampler2D u_opacityMap;
uniform sampler2D u_coatMap;
uniform sampler2D u_coatRoughnessMap;
uniform sampler2D u_coatNormalMap;
uniform float u_coat;
uniform float u_coatRoughness;
// How far a picture turns the coat, and how what the coat gives back grows
// as it is turned from the eye: the power of it, and a scale and a bias.
uniform float u_coatBump;
uniform vec3 u_coatEdge;
uniform vec3 u_tint;
uniform bool u_shiny;
uniform bool u_glint;
uniform vec3 u_reads[MAPS];
uniform mat3 u_places[MAPS];
uniform float u_specular;
uniform float u_shine;
uniform float u_roughness;
uniform float u_metalness;
uniform float u_ior;
uniform float u_fresnel;
uniform vec3 u_eye;
uniform vec3 u_ambient;
uniform int u_count;
uniform vec3 u_lightColor[LIGHTS];
uniform vec4 u_lightPlace[LIGHTS];
uniform vec3 u_lightWay[LIGHTS];
uniform vec3 u_lightFade[LIGHTS];
uniform vec2 u_lightCone[LIGHTS];
// The surroundings, folded and blurred: whether there are any, the last of
// the cube's levels, how far below the horizon they are dimmed (-1 is not
// at all) and how bright they are; and how they are turned.
uniform samplerCube u_probe;
uniform vec4 u_probing;
uniform mat3 u_probeTurn;
// What is round a reflection probe, as a cube like that of the
// surroundings: whether there is one, and whether what is read of it is
// put right for where the surface is; where the probe looked from, and the
// corners of its box.
uniform samplerCube u_mirror;
uniform vec2 u_mirroring;
uniform vec3 u_mirrorAt;
uniform vec3 u_mirrorMin;
uniform vec3 u_mirrorMax;
// How what a surface gives back of its surroundings as it is turned from
// the eye is scaled and shifted.
uniform vec2 u_edge;
uniform vec4 u_fog;
uniform vec4 u_fogDepth;
uniform vec4 u_fogHeight;
uniform vec2 u_fogLet;
uniform float u_far;
out vec4 fragColor;
${at}
// What is read of the surroundings is brought under one before the tone
// mapping, where there is any.
vec3 exposed(vec3 c) {
    return u_tonemap == 0 ? c : vec3(1.0) - exp(-c * u_probing.w);
}

float horizon(vec3 way) {
    float low = u_probing.z;
    if (low <= -1.0) return 1.0;
    float middle = 0.5 + 0.5 * low;
    return mix(1.0, smoothstep(middle * 0.25, middle + 0.25, way.y), low + 1.0);
}

// What the surroundings light a surface with from all round: the last
// level of the cube.
vec3 around(vec3 N) {
    vec3 way = u_probeTurn * N;
    return exposed(textureLod(u_probe, way, u_probing.y).rgb * horizon(way));
}

// What a DefaultMaterial gives back of them, the rougher from the further
// down the levels.
vec3 glossy(vec3 N, vec3 V, float rough) {
    float sigma = smoothstep(0.0, 1.0, clamp(rough, 0.0001, 1.0));
    vec3 way = u_probeTurn * reflect(-V, N);
    float NdotL = clamp(dot(way, N), 0.0, 0.999995);
    float k = sigma * 0.31830988618;
    float seen = clamp((NdotL / (NdotL * (1.0 - k) + k) + (1.0 - k * k)) * 0.5, 0.0, 1.0);
    return seen * exposed(textureLod(u_probe, way, sigma * (u_probing.y - 1.0)).rgb * horizon(way));
}

// And what a PrincipledMaterial does, which gives back F of them.
vec3 mirrored(vec3 N, vec3 V, vec3 F, float roughness) {
    float level = clamp(roughness * 5.0, 0.0, u_probing.y - 1.0);
    vec3 way = u_probeTurn * normalize(reflect(-V, N));
    vec3 read = textureLod(u_probe, way, level).rgb * horizon(way);
    vec4 r = roughness * vec4(-1.0, -0.0275, -0.572, 0.022) + vec4(1.0, 0.0425, 1.04, -0.04);
    float a004 = min(r.x * r.x, exp2(-9.28 * clamp(dot(N, V), 0.0, 1.0))) * r.x + r.y;
    vec2 brdf = vec2(-1.04, 1.04) * a004 + r.zw;
    return exposed(read * (F * brdf.x + brdf.y));
}

// The way the cube of a reflection probe is read for what lies a way from
// a surface: that way, or, put right, the way from where the probe looked
// to where a line that way from the surface leaves the probe's box.
vec3 righted(vec3 way) {
    if (u_mirroring.y < 0.5) return way;
    vec3 furthest = max((u_mirrorMax - v_position) / way, (u_mirrorMin - v_position) / way);
    return v_position + way * min(min(furthest.x, furthest.y), furthest.z) - u_mirrorAt;
}

// What a surface takes of that cube, as it would of the surroundings': from
// all round, and what each of the two kinds of material gives back. It is
// neither dimmed below a horizon nor brought under one.
vec3 aroundHere(vec3 N) {
    return textureLod(u_mirror, righted(N), 5.0).rgb;
}

vec3 glossyHere(vec3 N, vec3 V, float rough) {
    float sigma = smoothstep(0.0, 1.0, clamp(rough, 0.0001, 1.0));
    vec3 way = reflect(-V, N);
    float NdotL = clamp(dot(way, N), 0.0, 0.999995);
    float k = sigma * 0.31830988618;
    float seen = clamp((NdotL / (NdotL * (1.0 - k) + k) + (1.0 - k * k)) * 0.5, 0.0, 1.0);
    return seen * textureLod(u_mirror, righted(way), sigma * 4.0).rgb;
}

vec3 mirroredHere(vec3 N, vec3 V, vec3 F, float roughness) {
    vec3 read = textureLod(u_mirror, righted(normalize(reflect(-V, N))), clamp(roughness * 5.0, 0.0, 4.0)).rgb;
    vec4 r = roughness * vec4(-1.0, -0.0275, -0.572, 0.022) + vec4(1.0, 0.0425, 1.04, -0.04);
    float a004 = min(r.x * r.x, exp2(-9.28 * clamp(dot(N, V), 0.0, 1.0))) * r.x + r.y;
    vec2 brdf = vec2(-1.04, 1.04) * a004 + r.zw;
    return read * (F * brdf.x + brdf.y);
}

bool has(int which) {
    return u_reads[which].x > 0.5;
}

// Whether a picture is in linear light already, as one of fractions is.
// Qt takes it so where it is a PrincipledMaterial's colour, and nowhere
// else: a DefaultMaterial's colour and any material's glow are read as a
// screen shows them whatever they are.
bool plain(int which) {
    return u_principled && u_reads[which].x > 1.5;
}

vec2 placed(int which) {
    return (u_places[which] * vec3(u_reads[which].z > 0.5 ? v_uv1 : v_uv, 1.0)).xy;
}

float channel(sampler2D map, int which) {
    return texture(map, placed(which))[int(u_reads[which].y)];
}

float average(vec4 read) {
    return (read.r + read.g + read.b) / 3.0;
}

float schlick(float value) {
    float n = 1.0 - value;
    float n2 = n * n;
    return n2 * n2 * n;
}

float ggx2cos(float cosine, float alpha) {
    float k = 0.5 * alpha;
    return 0.5 / (cosine * (1.0 - k) + k);
}

// How much of a light a rough surface gives back all round.
float burley(vec3 N, vec3 L, vec3 V, float roughness) {
    vec3 H = normalize(V + L);
    float LdotH = max(0.0, dot(L, H));
    float NdotV = max(0.0, dot(N, V));
    float NdotL = max(0.0, dot(N, L));
    float at90 = 0.5 + 2.0 * LdotH * LdotH * roughness;
    return mix(1.0, at90, schlick(NdotL)) * mix(1.0, at90, schlick(NdotV)) * NdotL;
}

// And how much it gives back as the light's own shine.
vec3 ggx(vec3 N, vec3 L, vec3 V, vec3 f0, float roughness) {
    float NdotL = max(0.0, dot(N, L));
    float NdotV = max(0.0, dot(N, V));
    vec3 H = normalize(V + L);
    float LdotH = max(0.0, dot(L, H));
    float NdotH = max(0.001, dot(N, H));
    float alpha = clamp(roughness * roughness, 0.001, 1.0);
    float alpha2 = alpha * alpha;
    float d = 1.0 + (alpha2 - 1.0) * NdotH * NdotH;
    float spread = alpha2 / (PI * d * d);
    float seen = ggx2cos(NdotL, alpha) * ggx2cos(NdotV, alpha);
    vec3 F = mix(vec3(schlick(LdotH)), vec3(1.0), f0);
    return NdotL * spread * F * seen;
}

// From nothing at one end to all at the other, slowly at both, whichever of
// the ends is the greater.
float eased(float from, float to, float at) {
    float t = clamp((at - from) / (to - from), 0.0, 1.0);
    return t * t * (3.0 - 2.0 * t);
}

// Fog, by Qt's own sums: more of it the further a surface is from the eye,
// and the lower it lies, in place of what the surface gives back. Where it
// lets light through, what is brighter than the fog shows in it, the less
// the further off. How thick the fog is and the curve of the height are not
// heeded for the height, as Qt does not heed them.
void fogged(inout vec3 given, inout vec3 shine, inout vec3 diffuse) {
    float amount = 0.0;
    vec3 colour = u_fog.rgb;
    if (u_fogDepth.w > 0.5) {
        float far = eased(u_fogDepth.x, u_fogDepth.y > 0.0 ? u_fogDepth.y : u_far, length(u_eye - v_position));
        amount = pow(far, u_fogDepth.z) * u_fog.a;
        if (u_fogLet.y > 0.5) colour = mix(max(given + shine + diffuse, colour), colour, pow(far, u_fogLet.x));
    }
    if (u_fogHeight.w > 0.5) amount = max(amount, eased(u_fogHeight.x, u_fogHeight.y, v_position.y));
    given = given * (1.0 - amount) + colour * amount;
    shine *= 1.0 - amount;
    diffuse *= 1.0 - amount;
}

void main() {
    vec4 base = u_color;
    if (u_colors) base *= v_color;
    if (has(BASE)) {
        vec4 picture = texture(u_map, placed(BASE));
        base *= vec4(plain(BASE) ? picture.rgb : toLinear(picture.rgb), picture.a);
    }
    // How much of the colour is there is all of it where the material says
    // nothing is seen through it; how much of the material is, is its own.
    if (u_cutoff >= 0.0 && base.a < u_cutoff) discard;
    if (u_solid) base.a = 1.0;
    float alpha = base.a * u_opacity;
    if (has(OPACITY)) {
        float there = channel(u_opacityMap, OPACITY);
        alpha *= u_inverted ? 1.0 - there : there;
    }
    vec3 sum = base.rgb;
    if (u_lit) {
        vec3 N = normalize(v_normal);
        float side = u_sided && !gl_FrontFacing ? -1.0 : 1.0;
        // The frame a way of facing read from a picture is in: the mesh's
        // own, or where it has none, the way the first of the pictures
        // lies across the surface.
        int turned = has(BUMP) ? BUMP : has(NORMAL) ? NORMAL : has(COAT_NORMAL) ? COAT_NORMAL : -1;
        vec3 T = vec3(0.0);
        vec3 B = vec3(0.0);
        if (turned >= 0) {
            if (u_framed) {
                T = normalize(v_tangent);
                B = normalize(v_binormal);
            } else {
                vec2 at = placed(turned);
                vec2 across = dFdx(at);
                vec2 down = dFdy(at);
                T = (down.y * dFdx(v_position) - across.y * dFdy(v_position)) / (across.x * down.y - across.y * down.x);
                T = normalize(T - dot(N, T) * N);
                B = cross(N, T);
            }
            T *= side;
            B *= side;
        }
        N *= side;
        // A clear coat faces as the shape does, or as its own picture says,
        // whatever a picture says of what is under it.
        vec3 coated = N;
        if (has(COAT_NORMAL)) {
            vec3 way = texture(u_coatNormalMap, placed(COAT_NORMAL)).xyz * 2.0 - vec3(1.0);
            coated = normalize(mat3(T, B, N) * (way * vec3(u_coatBump, u_coatBump, 1.0)));
        }
        if (has(BUMP)) {
            // A picture of heights: how it rises to the right and upward
            // is how far the surface leans from them.
            vec2 at = placed(BUMP);
            vec2 unit = 1.0 / vec2(textureSize(u_normalMap, 0));
            float here = average(texture(u_normalMap, at));
            float du = average(texture(u_normalMap, vec2(at.x + unit.x, at.y))) - here;
            float dv = average(texture(u_normalMap, vec2(at.x, at.y + unit.y))) - here;
            vec3 n = normalize(vec3(-u_bump * du, -u_bump * dv, 1.0));
            N = normalize(N + n.x * T + n.y * B + n.z * N);
        } else if (has(NORMAL)) {
            vec3 way = texture(u_normalMap, placed(NORMAL)).xyz * 2.0 - vec3(1.0);
            N = normalize(mat3(T, B, N) * (way * vec3(u_bump, u_bump, 1.0)));
        }
        float roughness = u_roughness;
        if (has(ROUGHNESS)) roughness *= channel(u_roughnessMap, ROUGHNESS);
        float metalness = u_metalness;
        if (has(METALNESS)) metalness = clamp(metalness * channel(u_metalnessMap, METALNESS), 0.0, 1.0);
        float reached = 1.0;
        if (has(OCCLUSION)) reached = channel(u_occlusionMap, OCCLUSION) * u_occlusion;
        vec3 given = u_emissive;
        if (has(EMISSIVE)) {
            vec3 picture = texture(u_emissiveMap, placed(EMISSIVE)).rgb;
            given *= toLinear(picture);
        }
        float coat = u_coat;
        if (has(COAT)) coat *= channel(u_coatMap, COAT);
        float coatRoughness = u_coatRoughness;
        if (has(COAT_ROUGHNESS)) coatRoughness = clamp(coatRoughness * channel(u_coatRoughnessMap, COAT_ROUGHNESS), 0.0, 1.0);
        vec3 coating = vec3(0.0);
        vec3 V = normalize(u_eye - v_position);
        vec3 diffuse = u_ambient * (1.0 - metalness) * base.rgb;
        vec3 shine = vec3(0.0);
        float bent = ((u_ior - 1.0) * (u_ior - 1.0)) / ((u_ior + 1.0) * (u_ior + 1.0));
        vec3 f0 = vec3(bent) * (1.0 - metalness) + base.rgb * metalness;
        bool coats = u_principled && u_coat > 0.0;
        // What a surface that is no metal gives back of a light can take
        // the surface's own colour.
        vec3 tint = mix(vec3(1.0), u_tint, 1.0 - metalness);
        float NdotV = clamp(dot(N, V), 0.0, 1.0);
        float edge = u_fresnel == 0.0 ? 1.0 : pow(1.0 - NdotV, u_fresnel);
        vec3 turning = f0 + (max(vec3(1.0 - roughness), f0) - f0) * edge;
        // How much a surface gives back as shine: a DefaultMaterial in its
        // own colour, a PrincipledMaterial all of it where it is metal. The
        // lights heed the first, and of the second only whether there is
        // any; the surroundings heed both. What a graph draws gives a light
        // back in the light's colour.
        vec3 amount = u_principled ? vec3(metalness + u_specular * (1.0 - metalness)) * clamp(u_edge.y + u_edge.x * turning, 0.0, 1.0) : (u_glint ? vec3(1.0) : base.rgb) * u_specular * turning;
        for (int index = 0; index < u_count; index++) {
            vec3 L = -u_lightWay[index];
            float fade = 1.0;
            float kind = u_lightPlace[index].w;
            if (kind > 0.5) {
                vec3 to = u_lightPlace[index].xyz - v_position;
                float far = max(length(to), 0.000001);
                L = to / far;
                vec3 by = u_lightFade[index];
                fade = 1.0 / (by.x + by.y * far + by.z * far * far);
                if (kind > 1.5) {
                    vec2 cone = u_lightCone[index];
                    fade *= smoothstep(cone.x, max(cone.y, cone.x + 0.0001), dot(-L, u_lightWay[index]));
                }
            }
            vec3 light = u_lightColor[index] * fade;
            if (u_principled) {
                // Qt takes what is metal out of the light here, and out of
                // the sum of them once more below.
                diffuse += base.rgb * light * (1.0 - metalness) * burley(N, L, V, roughness);
                if (u_shiny) {
                    shine += light * tint * ggx(N, L, V, f0, roughness);
                    if (coats) coating += light * ggx(coated, L, V, vec3(bent), coatRoughness);
                }
            } else {
                diffuse += base.rgb * light * max(0.0, dot(N, L));
                if (u_specular > 0.0) shine += light * amount * pow(max(0.0, dot(normalize(V + L), N)), u_shine);
            }
        }
        // What a light gives a surface all round is less where less of the
        // light reaches it.
        diffuse *= reached;
        if (u_mirroring.x > 0.5) {
            // What is round a reflection probe is in place of the
            // surroundings, and is not less where less light reaches.
            if (u_principled) {
                diffuse += base.rgb * (1.0 - amount) * aroundHere(N);
                shine += tint * mirroredHere(N, V, amount, roughness);
                if (coats) coating += mirroredHere(coated, V, vec3(bent), coatRoughness);
            } else {
                diffuse += base.rgb * aroundHere(N);
                shine += amount * u_tint * glossyHere(N, V, roughness);
            }
        } else if (u_probing.x > 0.5 && u_probing.w >= 0.005) {
            if (u_principled) {
                diffuse += base.rgb * (1.0 - amount) * around(N) * reached;
                shine += tint * mirrored(N, V, amount, roughness) * reached;
                if (coats) coating += mirrored(coated, V, vec3(bent), coatRoughness) * reached;
            } else {
                diffuse += base.rgb * around(N) * reached;
                shine += amount * u_tint * glossy(N, V, roughness) * reached;
            }
        }
        if (u_principled) diffuse *= 1.0 - metalness;
        if (u_fogDepth.w + u_fogHeight.w > 0.5) fogged(given, shine, diffuse);
        sum = diffuse + shine + given;
        // What is under a clear coat shows less the more the coat itself
        // gives back, which is more the further it is turned from the eye.
        if (coats) {
            float turn = clamp(pow(clamp(dot(coated, V), 0.0, 1.0), u_coatEdge.x), 0.0, 1.0);
            vec3 back = vec3(bent) + (vec3(1.0) - vec3(bent)) * (1.0 - turn);
            back = clamp(vec3(u_coatEdge.z) + u_coatEdge.y * back, 0.0, 1.0);
            sum = sum * (1.0 - coat * back) + coating * coat;
        }
    }
    fragColor = vec4(tonemap(sum) * alpha, alpha);
}
`,ct=`u_all.u_world.u_facing.u_point.u_skinned.u_bones.u_morphs.u_morphAt.u_morphBy.u_morphed.u_instanced.u_above.u_color.u_opacity.u_emissive.u_lit.u_framed.u_inverted.u_bump.u_occlusion.u_normalMap.u_roughnessMap.u_metalnessMap.u_occlusionMap.u_emissiveMap.u_opacityMap.u_coatMap.u_coatRoughnessMap.u_coatNormalMap.u_coat.u_coatRoughness.u_coatBump.u_coatEdge.u_tint.u_shiny.u_glint.u_reads.u_places.u_colors.u_sided.u_principled.u_solid.u_cutoff.u_map.u_specular.u_shine.u_roughness.u_metalness.u_ior.u_fresnel.u_eye.u_ambient.u_count.u_lightColor.u_lightPlace.u_lightWay.u_lightFade.u_lightCone.u_tonemap.u_probe.u_probing.u_probeTurn.u_mirror.u_mirroring.u_mirrorAt.u_mirrorMin.u_mirrorMax.u_edge.u_fog.u_fogDepth.u_fogHeight.u_fogLet.u_far`.split(`.`),lt=`#version 300 es
out vec2 v_at;
void main() {
    v_at = vec2(float((gl_VertexID << 1) & 2), float(gl_VertexID & 2)) * 2.0 - 1.0;
    gl_Position = vec4(v_at, 0.0, 1.0);
}
`,ut=`
uniform int u_side;
in vec2 v_at;

vec3 outward() {
    if (u_side == 0) return vec3(1.0, -v_at.y, -v_at.x);
    if (u_side == 1) return vec3(-1.0, -v_at.y, v_at.x);
    if (u_side == 2) return vec3(v_at.x, 1.0, v_at.y);
    if (u_side == 3) return vec3(v_at.x, -1.0, -v_at.y);
    if (u_side == 4) return vec3(v_at.x, -v_at.y, 1.0);
    return vec3(-v_at.x, -v_at.y, -1.0);
}
`,dt=`#version 300 es
precision highp float;
uniform sampler2D u_from;
uniform bool u_screen;
out vec4 fragColor;
${ut}
void main() {
    vec3 v = normalize(outward());
    vec2 uv = vec2(atan(v.z, v.x), asin(v.y)) * vec2(0.1591, 0.3183) + 0.5;
    vec4 read = texture(u_from, uv);
    if (u_screen) read.rgb = read.rgb * (read.rgb * (read.rgb * 0.305306011 + 0.682171111) + 0.012522878);
    fragColor = read;
}
`,ft=1024,pt=`#version 300 es
precision highp float;
const float PI = 3.14159265359;
uniform samplerCube u_from;
uniform int u_ways;
uniform float u_roughness;
uniform float u_resolution;
uniform bool u_round;
out vec4 fragColor;
${ut}
float radicalInverse(uint bits) {
    bits = (bits << 16u) | (bits >> 16u);
    bits = ((bits & 0x55555555u) << 1u) | ((bits & 0xAAAAAAAAu) >> 1u);
    bits = ((bits & 0x33333333u) << 2u) | ((bits & 0xCCCCCCCCu) >> 2u);
    bits = ((bits & 0x0F0F0F0Fu) << 4u) | ((bits & 0xF0F0F0F0u) >> 4u);
    bits = ((bits & 0x00FF00FFu) << 8u) | ((bits & 0xFF00FF00u) >> 8u);
    return float(bits) * 2.3283064365386963e-10;
}

mat3 frame(vec3 normal) {
    vec3 bitangent = vec3(0.0, 1.0, 0.0);
    float up = dot(normal, vec3(0.0, 1.0, 0.0));
    if (1.0 - abs(up) <= 0.0000001) bitangent = up > 0.0 ? vec3(0.0, 0.0, 1.0) : vec3(0.0, 0.0, -1.0);
    vec3 tangent = normalize(cross(bitangent, normal));
    return mat3(tangent, cross(normal, tangent), normal);
}

float spread(float NdotH, float roughness) {
    float a = NdotH * roughness;
    float k = roughness / (1.0 - NdotH * NdotH + a * a);
    return k * k * (1.0 / PI);
}

void main() {
    vec3 N = normalize(outward());
    // A surface that is not rough at all gives back what is the way it faces.
    if (!u_round && u_roughness == 0.0) {
        fragColor = vec4(textureLod(u_from, N, 0.0).rgb, 1.0);
        return;
    }
    mat3 about = frame(N);
    vec3 color = vec3(0.0);
    float weight = 0.0;
    for (int index = 0; index < u_ways; index++) {
        vec2 xi = vec2(float(index) / float(u_ways), radicalInverse(uint(index)));
        float cosine;
        float sine;
        float chance;
        if (u_round) {
            cosine = sqrt(1.0 - xi.y);
            sine = sqrt(xi.y);
            chance = cosine / PI;
        } else {
            float alpha = u_roughness * u_roughness;
            cosine = clamp(sqrt((1.0 - xi.y) / (1.0 + (alpha * alpha - 1.0) * xi.y)), 0.0, 1.0);
            sine = sqrt(1.0 - cosine * cosine);
            chance = spread(cosine, alpha) / 4.0;
        }
        float phi = 2.0 * PI * xi.x;
        vec3 H = about * normalize(vec3(sine * cos(phi), sine * sin(phi), cosine));
        float level = 0.5 * log2(6.0 * u_resolution * u_resolution / (float(u_ways) * chance));
        if (u_round) color += textureLod(u_from, H, level).rgb;
        else {
            vec3 L = normalize(reflect(-N, H));
            float NdotL = dot(N, L);
            if (NdotL > 0.0) {
                color += textureLod(u_from, L, level).rgb * NdotL;
                weight += NdotL;
            }
        }
    }
    fragColor = vec4(weight != 0.0 ? color / weight : color / float(u_ways), 1.0);
}
`,mt=16,ht=`#version 300 es
precision highp float;
uniform samplerCube u_from;
uniform vec4 u_few[${mt}];
uniform int u_count;
out vec4 fragColor;
${ut}
void main() {
    vec3 N = normalize(outward());
    vec3 tangent = normalize(cross(abs(N.z) < 0.999 ? vec3(0.0, 0.0, 1.0) : vec3(1.0, 0.0, 0.0), N));
    mat3 about = mat3(tangent, cross(N, tangent), N);
    vec3 color = vec3(0.0);
    float weight = 0.0;
    for (int index = 0; index < u_count; index++) {
        vec4 way = u_few[index];
        color += textureLod(u_from, about * way.xyz, way.w).rgb * way.z;
        weight += way.z;
    }
    fragColor = vec4(color / weight, 1.0);
}
`,gt=`#version 300 es
uniform mat4 u_back;
uniform mat3 u_eye;
uniform mat3 u_turn;
out vec3 v_way;
void main() {
    vec2 at = vec2(float((gl_VertexID << 1) & 2), float(gl_VertexID & 2)) * 2.0 - 1.0;
    gl_Position = vec4(at, 0.0, 1.0);
    v_way = u_turn * (u_eye * (u_back * gl_Position).xyz);
}
`,_t=`#version 300 es
precision highp float;
uniform samplerCube u_from;
uniform float u_level;
uniform float u_exposure;
in vec3 v_way;
out vec4 fragColor;
${at}
void main() {
    vec3 read = textureLod(u_from, normalize(v_way), u_level).rgb;
    if (u_tonemap != 0) read = vec3(1.0) - exp(-read * u_exposure);
    fragColor = vec4(tonemap(read), 1.0);
}
`,vt=`#version 300 es
out vec2 v_at;
void main() {
    v_at = vec2(float((gl_VertexID << 1) & 2), float(gl_VertexID & 2));
    gl_Position = vec4(v_at * 2.0 - 1.0, 0.0, 1.0);
}
`,yt=`#version 300 es
precision highp float;
uniform sampler2D u_from;
uniform int u_tonemap;
uniform vec4 u_grade;
uniform bvec2 u_fine;
uniform vec4 u_adjust;
uniform vec4 u_vignette;
uniform vec2 u_vignetting;
in vec2 v_at;
out vec4 fragColor;

vec3 filmic(vec3 c, float white) {
    const float A = 0.22 * 2.0 * 2.0;
    const float B = 0.30 * 2.0;
    const float C = 0.10;
    const float D = 0.20;
    const float E = 0.01;
    const float F = 0.30;
    vec3 toned = ((c * (A * c + C * B) + D * E) / (c * (A * c + B) + D * F)) - E / F;
    float most = ((white * (A * white + C * B) + D * E) / (white * (A * white + B) + D * F)) - E / F;
    return clamp(toned / most, vec3(0.0), vec3(1.0));
}

vec3 aces(vec3 c, float white) {
    const float A = 2.51 * 0.85 * 0.85;
    const float B = 0.03 * 0.85;
    const float C = 2.43 * 0.85 * 0.85;
    const float D = 0.59 * 0.85;
    const float E = 0.14;
    vec3 toned = (c * (A * c + B)) / (c * (C * c + D) + E);
    float most = (white * (A * white + B)) / (white * (C * white + D) + E);
    return clamp(toned / most, vec3(0.0), vec3(1.0));
}

vec3 reinhard(vec3 c, float white) {
    return clamp((white * c + c) / (c * white + white), vec3(0.0), vec3(1.0));
}

vec3 toScreen(vec3 c) {
    return mix(1.055 * pow(c, vec3(1.0 / 2.4)) - 0.055, 12.92 * c, lessThan(c, vec3(0.0031308)));
}

vec3 tonemap(vec3 c, float white) {
    if (u_tonemap == 0) return c;
    if (u_tonemap == 1) return toScreen(clamp(c, vec3(0.0), vec3(1.0)));
    c = max(vec3(0.0), c);
    if (u_tonemap == 2) return toScreen(aces(c, white));
    if (u_tonemap == 3) return toScreen(reinhard(c, white));
    return toScreen(filmic(c, white));
}

vec3 smoothed(vec3 color, float exposure, vec2 pixel) {
    vec3 nw = textureLod(u_from, v_at + vec2(-1.0, -1.0) * pixel, 0.0).xyz * exposure;
    vec3 ne = textureLod(u_from, v_at + vec2(1.0, -1.0) * pixel, 0.0).xyz * exposure;
    vec3 sw = textureLod(u_from, v_at + vec2(-1.0, 1.0) * pixel, 0.0).xyz * exposure;
    vec3 se = textureLod(u_from, v_at + vec2(1.0, 1.0) * pixel, 0.0).xyz * exposure;
    vec3 luma = vec3(0.299, 0.587, 0.114);
    float lumaNW = dot(nw, luma);
    float lumaNE = dot(ne, luma);
    float lumaSW = dot(sw, luma);
    float lumaSE = dot(se, luma);
    float lumaM = dot(color, luma);
    float least = min(lumaM, min(min(lumaNW, lumaNE), min(lumaSW, lumaSE)));
    float most = max(lumaM, max(max(lumaNW, lumaNE), max(lumaSW, lumaSE)));
    vec2 way = vec2(-((lumaNW + lumaNE) - (lumaSW + lumaSE)), (lumaNW + lumaSW) - (lumaNE + lumaSE));
    float less = max((lumaNW + lumaNE + lumaSW + lumaSE) * (0.25 / 8.0), 1.0 / 128.0);
    way = min(vec2(8.0), max(vec2(-8.0), way / (min(abs(way.x), abs(way.y)) + less))) * pixel;
    vec3 near = 0.5 * exposure * (textureLod(u_from, v_at + way * (1.0 / 3.0 - 0.5), 0.0).xyz + textureLod(u_from, v_at + way * (2.0 / 3.0 - 0.5), 0.0).xyz);
    vec3 far = near * 0.5 + 0.25 * exposure * (textureLod(u_from, v_at + way * -0.5, 0.0).xyz + textureLod(u_from, v_at + way * 0.5, 0.0).xyz);
    float lumaFar = dot(far, luma);
    return lumaFar < least || lumaFar > most ? near : far;
}

vec3 sharpened(vec3 e, float exposure, float amount) {
    ivec2 here = ivec2(gl_FragCoord.xy);
    vec3 a = texelFetch(u_from, here + ivec2(-1, -1), 0).rgb * exposure;
    vec3 b = texelFetch(u_from, here + ivec2(0, -1), 0).rgb * exposure;
    vec3 c = texelFetch(u_from, here + ivec2(1, -1), 0).rgb * exposure;
    vec3 d = texelFetch(u_from, here + ivec2(-1, 0), 0).rgb * exposure;
    vec3 f = texelFetch(u_from, here + ivec2(1, 0), 0).rgb * exposure;
    vec3 g = texelFetch(u_from, here + ivec2(-1, 1), 0).rgb * exposure;
    vec3 h = texelFetch(u_from, here + ivec2(0, 1), 0).rgb * exposure;
    vec3 i = texelFetch(u_from, here + ivec2(1, 1), 0).rgb * exposure;
    vec3 least = min(min(min(d, e), min(f, b)), h);
    least += min(min(min(least, a), min(g, c)), i);
    vec3 most = max(max(max(d, e), max(f, b)), h);
    most += max(max(max(most, a), max(g, c)), i);
    vec3 room = inversesqrt(clamp(min(least, 2.0 - most) / most, 0.0, 1.0));
    vec3 weight = -vec3(1.0) / (room * (8.0 - 3.0 * amount));
    return max(vec3(0.0), ((b + d + f + h) * weight + e) / (1.0 + 4.0 * weight));
}

void main() {
    vec4 source = textureLod(u_from, v_at, 0.0);
    float exposure = u_grade.x;
    vec3 color = source.rgb * exposure;
    if (u_fine.x) color = smoothed(color, exposure, 1.0 / vec2(textureSize(u_from, 0)));
    if (u_grade.z >= 0.001) color = sharpened(color, exposure, u_grade.z);
    if (u_fine.y) color += (fract(vec3(dot(vec2(171.0, 231.0), gl_FragCoord.xy)) / vec3(103.0, 71.0, 97.0)) - 0.5) / 255.0;
    color = tonemap(color, u_grade.y);
    if (u_adjust.x > 0.5) {
        color = mix(vec3(0.0), color, u_adjust.y);
        color = mix(vec3(0.5), color, u_adjust.z);
        color = mix(vec3(dot(vec3(1.0), color) * 0.33333), color, u_adjust.w);
    }
    if (u_vignette.w > 0.5) {
        vec2 uv = v_at * (1.0 - v_at.yx);
        float edge = pow(uv.x * uv.y * u_vignetting.x, u_vignetting.y);
        color = mix(u_vignette.rgb * edge, color, edge);
    }
    fragColor = vec4(color, source.a);
}
`,N,P,F,I,bt=!1;function xt(e,t){return e==null||e.given===t?!1:(e.given=t,!0)}function St(e,t){if(e==null)return!1;let n=e.given;if(n?.length===t.length){let e=Array.isArray(t)?Ct(n,t):wt(n,t);if(e===t.length)return!1;for(let r=e;r<t.length;r++)n[r]=t[r];return!0}return e.given=Float64Array.from(t),!0}function Ct(e,t){let n=0;for(;n<t.length&&e[n]===t[n];)n++;return n}function wt(e,t){let n=0;for(;n<t.length&&e[n]===t[n];)n++;return n}var L={f:(e,t)=>xt(e,t)&&P.uniform1f(e,t),i:(e,t)=>xt(e,t)&&P.uniform1i(e,t),fv:(e,t)=>St(e,t)&&P.uniform1fv(e,t),f2:(e,t)=>St(e,t)&&P.uniform2fv(e,t),f3:(e,t)=>St(e,t)&&P.uniform3fv(e,t),f4:(e,t)=>St(e,t)&&P.uniform4fv(e,t),i2:(e,t)=>St(e,t)&&P.uniform2iv(e,t),i4:(e,t)=>St(e,t)&&P.uniform4iv(e,t),m3:(e,t)=>St(e,t)&&P.uniformMatrix3fv(e,!1,t),m4:(e,t)=>St(e,t)&&P.uniformMatrix4fv(e,!1,t)};function R(e,t,n){let r=P.createProgram();for(let[n,i]of[[P.VERTEX_SHADER,e],[P.FRAGMENT_SHADER,t]]){let e=P.createShader(n);P.shaderSource(e,i),P.compileShader(e),P.getShaderParameter(e,P.COMPILE_STATUS)||console.warn(`View3D: ${P.getShaderInfoLog(e)}`),P.attachShader(r,e),P.deleteShader(e)}return P.linkProgram(r),P.getProgramParameter(r,P.LINK_STATUS)?{program:r,at:Object.fromEntries(n.map(e=>[e,P.getUniformLocation(r,e)]))}:(console.warn(`View3D: ${P.getProgramInfoLog(r)}`),null)}var Tt=new Set;function Et(e){return Tt.add(e),()=>Tt.delete(e)}function Dt(){N=P=F=I=void 0,bt=!1,Rt=$t=B=V=on=sn=Cr=void 0,Yt=H=U=W=G=yn=wn=null,K=q=Gn=Kn=qn=cr=pr=null,Vt=new WeakMap,Gt=new WeakMap,Jt=new WeakMap,un=new WeakMap,Cn=new WeakMap,Vn=new WeakMap,rr=new WeakMap,or=new WeakMap,Sr=new WeakMap,zn=new Map,ur=new Map}function Ot(){if(P!==void 0||(N=new OffscreenCanvas(1,1),P=N.getContext(`webgl2`,{antialias:!1,depth:!0})??null,!P))return P;if(N.addEventListener(`webglcontextlost`,e=>e.preventDefault()),N.addEventListener(`webglcontextrestored`,()=>{Dt();for(let e of[...Tt])e()}),I=R(ot,st,ct),!I)return P=null;bt=!!P.getExtension(`EXT_color_buffer_float`),P.useProgram(I.program),F=I.at,L.i(F.u_map,0),L.i(F.u_bones,1),L.i(F.u_morphed,It),L.i(F.u_probe,Ft),L.i(F.u_mirror,Lt),Nt.forEach((e,t)=>e&&L.i(F[e],Pt[t])),Rt=P.createTexture(),P.activeTexture(P.TEXTURE0+Ft),P.bindTexture(P.TEXTURE_CUBE_MAP,Rt);for(let e=0;e<6;e++)P.texImage2D(P.TEXTURE_CUBE_MAP_POSITIVE_X+e,0,P.RGBA,1,1,0,P.RGBA,P.UNSIGNED_BYTE,new Uint8Array(4));return P.texParameteri(P.TEXTURE_CUBE_MAP,P.TEXTURE_MIN_FILTER,P.NEAREST),P.texParameteri(P.TEXTURE_CUBE_MAP,P.TEXTURE_MAG_FILTER,P.NEAREST),P.activeTexture(P.TEXTURE0+Lt),P.bindTexture(P.TEXTURE_CUBE_MAP,Rt),P.activeTexture(P.TEXTURE0),P.pixelStorei(P.UNPACK_FLIP_Y_WEBGL,!0),P.vertexAttrib3f(1,0,0,1),P.vertexAttrib2f(2,0,0),P.vertexAttrib4f(3,1,1,1,1),P.vertexAttrib4f(4,0,0,0,0),P.vertexAttrib4f(5,0,0,0,0),P.vertexAttrib2f(6,0,0),P.vertexAttrib3f(7,1,0,0),P.vertexAttrib3f(8,0,1,0),P.vertexAttrib4f(13,0,0,0,0),P}var kt={1:5121,2:5120,3:5123,4:5122,5:5125,6:5124,9:5131,10:5126},At={1:0,2:3,3:2,4:1,5:5,6:6,7:4},jt=[`attr_pos`,`attr_norm`,`attr_uv0`,`attr_color`,`attr_joints`,`attr_weights`,`attr_uv1`,`attr_textan`,`attr_binormal`],Mt=[`map`,`normal`,`roughness`,`metalness`,`occlusion`,`emissive`,`opacity`,`bump`,`coat`,`coatRoughness`,`coatNormal`],Nt=[null,`u_normalMap`,`u_roughnessMap`,`u_metalnessMap`,`u_occlusionMap`,`u_emissiveMap`,`u_opacityMap`,`u_normalMap`,`u_coatMap`,`u_coatRoughnessMap`,`u_coatNormalMap`],Pt=[0,2,3,4,5,6,7,2,8,9,10],Ft=11,z=12,It=12,Lt=16,Rt,zt=8;function Bt(e){if(!e)return null;let{count:t,width:n,names:r,data:i}=e,a=P.createTexture();P.activeTexture(P.TEXTURE0+It),P.bindTexture(P.TEXTURE_2D_ARRAY,a),P.pixelStorei(P.UNPACK_FLIP_Y_WEBGL,!1),P.texImage3D(P.TEXTURE_2D_ARRAY,0,P.RGBA32F,n,n,r.length*t,0,P.RGBA,P.FLOAT,i),P.pixelStorei(P.UNPACK_FLIP_Y_WEBGL,!0),P.texParameteri(P.TEXTURE_2D_ARRAY,P.TEXTURE_MIN_FILTER,P.NEAREST),P.texParameteri(P.TEXTURE_2D_ARRAY,P.TEXTURE_MAG_FILTER,P.NEAREST),P.bindTexture(P.TEXTURE_2D_ARRAY,null),P.activeTexture(P.TEXTURE0);let o=e=>r.includes(e)?r.indexOf(e)*t:-1;return{texture:a,count:Math.min(zt,t),at:[o(`attr_pos`),o(`attr_norm`),o(`attr_textan`),o(`attr_binormal`)]}}var Vt=new WeakMap;function Ht(e){let t=Vt.get(e);if(t)return t;let n=P.createVertexArray();P.bindVertexArray(n),P.bindBuffer(P.ARRAY_BUFFER,P.createBuffer()),P.bufferData(P.ARRAY_BUFFER,e.vertices,P.STATIC_DRAW),jt.forEach((t,n)=>{let r=e.entries[t];r&&kt[r.type]&&(P.enableVertexAttribArray(n),P.vertexAttribPointer(n,Math.min(4,r.count),kt[r.type],r.type<9&&t!==`attr_joints`,e.stride,r.offset))});let r=0,i=0;e.indices&&(P.bindBuffer(P.ELEMENT_ARRAY_BUFFER,P.createBuffer()),P.bufferData(P.ELEMENT_ARRAY_BUFFER,e.indices,P.STATIC_DRAW),i=e.indices.BYTES_PER_ELEMENT,r=i===4?P.UNSIGNED_INT:i===2?P.UNSIGNED_SHORT:P.UNSIGNED_BYTE),P.bindVertexArray(null);let a=!!(e.entries.attr_joints&&e.entries.attr_weights),o=!!(e.entries.attr_textan&&e.entries.attr_binormal);return Vt.set(e,t={array:n,kind:r,size:i,mode:At[e.drawMode]??P.TRIANGLES,colors:!!e.entries.attr_color,jointed:a,framed:o,morphs:Bt(e.targets)}),t}var Ut={1:33071,2:33648,3:10497},Wt=()=>({RGBA8:[P.RGBA8,P.RGBA,P.UNSIGNED_BYTE],RGBA16F:[P.RGBA16F,P.RGBA,P.HALF_FLOAT],RGBA32F:[P.RGBA16F,P.RGBA,P.FLOAT],R8:[P.R8,P.RED,P.UNSIGNED_BYTE],R16F:[P.R16F,P.RED,P.HALF_FLOAT],R32F:[P.R16F,P.RED,P.FLOAT]}),Gt=new WeakMap,Kt=0;function qt(e,t=0){let n=e.element??e.data,r=e.view?Xt(e):Gt.get(n),i=!r;if(i&&Gt.set(n,r={texture:P.createTexture(),mipped:!1,turn:0,smaller:void 0,larger:void 0,across:void 0,down:void 0}),P.activeTexture(P.TEXTURE0+t),P.bindTexture(P.TEXTURE_2D,r.texture),!e.view){if(i&&e.data){let{pixels:t,width:n,height:r,format:i}=e.data,[a,o,s]=Wt()[i];P.pixelStorei(P.UNPACK_FLIP_Y_WEBGL,!1),P.pixelStorei(P.UNPACK_ALIGNMENT,1),P.texImage2D(P.TEXTURE_2D,0,a,n,r,0,o,s,t),P.pixelStorei(P.UNPACK_ALIGNMENT,4),P.pixelStorei(P.UNPACK_FLIP_Y_WEBGL,!0)}else!e.data&&(i||e.live&&r.turn!==Kt)&&(P.texImage2D(P.TEXTURE_2D,0,P.RGBA,P.RGBA,P.UNSIGNED_BYTE,e.element),r.mipped=!1,r.turn=Kt)}e.mip&&!r.mipped&&(P.generateMipmap(P.TEXTURE_2D),r.mipped=!0);let a=e.min===1,o=e.mip===0?a?P.NEAREST:P.LINEAR:e.mip===1?a?P.NEAREST_MIPMAP_NEAREST:P.LINEAR_MIPMAP_NEAREST:a?P.NEAREST_MIPMAP_LINEAR:P.LINEAR_MIPMAP_LINEAR,s=e.mag===1?P.NEAREST:P.LINEAR,c=Ut[e.horizontal]??P.REPEAT,l=Ut[e.vertical]??P.REPEAT;(e.view||r.smaller!==o||r.larger!==s||r.across!==c||r.down!==l)&&(P.texParameteri(P.TEXTURE_2D,P.TEXTURE_MIN_FILTER,o),P.texParameteri(P.TEXTURE_2D,P.TEXTURE_MAG_FILTER,s),P.texParameteri(P.TEXTURE_2D,P.TEXTURE_WRAP_S,c),P.texParameteri(P.TEXTURE_2D,P.TEXTURE_WRAP_T,l),e.view||Object.assign(r,{smaller:o,larger:s,across:c,down:l})),t&&P.activeTexture(P.TEXTURE0)}var Jt=new WeakMap,Yt=null;function Xt(e){let t=Jt.get(e.element);return t&&(e.down?t.down:t.up)||(Yt||(Yt={texture:P.createTexture(),mipped:!1},P.activeTexture(P.TEXTURE0+z),P.bindTexture(P.TEXTURE_2D,Yt.texture),P.texImage2D(P.TEXTURE_2D,0,P.RGBA,1,1,0,P.RGBA,P.UNSIGNED_BYTE,new Uint8Array(4))),Yt)}function Zt(e,t,n,r){let i=Jt.get(e);i||Jt.set(e,i={width:0,height:0,up:null,down:null});let a=i.width!==t||i.height!==n;Object.assign(i,{width:t,height:n}),P.activeTexture(P.TEXTURE0+z),P.bindFramebuffer(P.READ_FRAMEBUFFER,null);for(let[e,o]of[[1,`up`],[2,`down`]]){if(!(r&e))continue;let s=i[o],c=!s;c&&(s=i[o]={texture:P.createTexture(),frame:P.createFramebuffer(),mipped:!1}),P.bindTexture(P.TEXTURE_2D,s.texture),(c||a)&&P.texImage2D(P.TEXTURE_2D,0,P.RGBA8,t,n,0,P.RGBA,P.UNSIGNED_BYTE,null),P.bindFramebuffer(P.DRAW_FRAMEBUFFER,s.frame),c&&P.framebufferTexture2D(P.DRAW_FRAMEBUFFER,P.COLOR_ATTACHMENT0,P.TEXTURE_2D,s.texture,0),e===1?P.blitFramebuffer(0,0,t,n,0,0,t,n,P.COLOR_BUFFER_BIT,P.NEAREST):P.blitFramebuffer(0,0,t,n,0,n,t,0,P.COLOR_BUFFER_BIT,P.NEAREST),s.mipped=!1}P.bindFramebuffer(P.FRAMEBUFFER,null)}function Qt(e,t,n=bt?P.RGBA16F:P.RGBA8){let r=P.createTexture();return P.activeTexture(P.TEXTURE0+z),P.bindTexture(P.TEXTURE_CUBE_MAP,r),P.texStorage2D(P.TEXTURE_CUBE_MAP,t,n,e,e),P.texParameteri(P.TEXTURE_CUBE_MAP,P.TEXTURE_MIN_FILTER,P.LINEAR_MIPMAP_LINEAR),P.texParameteri(P.TEXTURE_CUBE_MAP,P.TEXTURE_MAG_FILTER,P.LINEAR),P.texParameteri(P.TEXTURE_CUBE_MAP,P.TEXTURE_WRAP_S,P.CLAMP_TO_EDGE),P.texParameteri(P.TEXTURE_CUBE_MAP,P.TEXTURE_WRAP_T,P.CLAMP_TO_EDGE),r}var $t,B,V,en=[`u_from`,`u_ways`,`u_roughness`,`u_resolution`,`u_round`,`u_side`];function tn(){P.bindVertexArray(null),P.disable(P.DEPTH_TEST),P.disable(P.BLEND),P.disable(P.CULL_FACE),P.depthMask(!1)}function nn(e,t,n,r){P.viewport(0,0,n,n);for(let n=0;n<6;n++)P.framebufferTexture2D(P.FRAMEBUFFER,P.COLOR_ATTACHMENT0,P.TEXTURE_CUBE_MAP_POSITIVE_X+n,e,t),L.i(r.u_side,n),P.drawArrays(P.TRIANGLES,0,3)}function rn(e,t,n,r){P.activeTexture(P.TEXTURE0+z),P.bindTexture(P.TEXTURE_CUBE_MAP,e),P.useProgram(B.program),L.i(B.at.u_from,z),L.i(B.at.u_ways,ft),L.f(B.at.u_resolution,n);for(let e=0;e<r;e++)L.f(B.at.u_roughness,e/(r-2)),L.i(B.at.u_round,+(e===r-1)),nn(t,e,n>>e,B.at)}function an(e,t){let n=e**4,r=4*Math.PI/(6*t*t),i=[];for(let t=0;t<128&&i.length<64;t++){let a=0;for(let e=t,n=.5;e;e>>=1,n/=2)e&1&&(a+=n);let o=2*Math.PI*t/mt,s=Math.sqrt((1-a)/(1+(n-1)*a)),c=Math.sqrt(1-s*s),l=2*s*s-1;if(l<=1e-6)continue;let u=1/(mt*(n/(Math.PI*(s*s*(n-1)+1)**2)/4+1e-4)+1e-4);i.push(2*s*c*Math.cos(o),2*s*c*Math.sin(o),l,e===0?0:.5*Math.log2(u/r))}return i}var on,sn;function cn(e,t,n,r){P.activeTexture(P.TEXTURE0+z),P.bindTexture(P.TEXTURE_CUBE_MAP,e),P.useProgram(on.program),L.i(on.at.u_from,z);for(let e=0;e<r-1;e++){let i=an(e/(r-2),n);L.f4(on.at[`u_few[0]`],i),L.i(on.at.u_count,i.length/4),nn(t,e,n>>e,on.at)}P.useProgram(B.program),L.i(B.at.u_from,z),L.i(B.at.u_ways,n/4),L.f(B.at.u_resolution,n),L.f(B.at.u_roughness,0),L.i(B.at.u_round,1),sn||(sn=P.createSampler(),P.samplerParameteri(sn,P.TEXTURE_MIN_FILTER,P.LINEAR),P.samplerParameteri(sn,P.TEXTURE_MAG_FILTER,P.LINEAR),P.samplerParameteri(sn,P.TEXTURE_WRAP_S,P.CLAMP_TO_EDGE),P.samplerParameteri(sn,P.TEXTURE_WRAP_T,P.CLAMP_TO_EDGE)),P.bindSampler(z,sn),nn(t,r-1,n>>r-1,B.at),P.bindSampler(z,null)}function ln(e){let{width:t,levels:n}=e;if(!n||t>P.getParameter(P.MAX_CUBE_MAP_TEXTURE_SIZE))return null;let r=Qt(t,n.length,P.RGBA16F);return P.pixelStorei(P.UNPACK_FLIP_Y_WEBGL,!1),n.forEach((e,n)=>{let r=Math.max(1,t>>n);e.forEach((e,t)=>P.texSubImage2D(P.TEXTURE_CUBE_MAP_POSITIVE_X+t,n,0,0,r,r,P.RGBA,P.HALF_FLOAT,e))}),P.pixelStorei(P.UNPACK_FLIP_Y_WEBGL,!0),P.activeTexture(P.TEXTURE0),e.spent(),{cube:r,levels:n.length}}var un=new WeakMap,dn=6;function fn(e){let t=e.element??e.data,n=un.get(t);if(n!==void 0)return n;if(e.data?.baked&&e.data.sides===6)return!e.data.levels&&e.data.reread?(e.data.reread(),null):(un.set(t,n=ln(e.data)),n);if($t??=R(lt,dt,[`u_from`,`u_screen`,`u_side`]),B??=R(lt,pt,en),!$t||!B)return un.set(t,null),null;let r=e.data?.height??e.element.naturalHeight??e.element.height,i=Math.max(512,Math.floor(r*.5)),a=Math.min(Math.floor(Math.log2(i))+1,dn);tn();let o=P.createFramebuffer();P.bindFramebuffer(P.FRAMEBUFFER,o);let s=Qt(i,Math.floor(Math.log2(i))+1);qt(e,z);let c=Gt.get(t);c&&(c.smaller=void 0),P.activeTexture(P.TEXTURE0+z),P.texParameteri(P.TEXTURE_2D,P.TEXTURE_MIN_FILTER,P.LINEAR),P.texParameteri(P.TEXTURE_2D,P.TEXTURE_MAG_FILTER,P.LINEAR),P.texParameteri(P.TEXTURE_2D,P.TEXTURE_WRAP_S,P.CLAMP_TO_EDGE),P.texParameteri(P.TEXTURE_2D,P.TEXTURE_WRAP_T,P.CLAMP_TO_EDGE),P.useProgram($t.program),L.i($t.at.u_from,z),L.i($t.at.u_screen,+!e.data?.linear),nn(s,0,i,$t.at),P.generateMipmap(P.TEXTURE_CUBE_MAP);let l=Qt(i,a);return rn(s,l,i,a),P.bindFramebuffer(P.FRAMEBUFFER,null),P.deleteFramebuffer(o),P.deleteTexture(s),P.activeTexture(P.TEXTURE0),P.useProgram(I.program),un.set(t,n={cube:l,levels:a}),n}function pn(e,t,n,r,i){V??=R(gt,_t,[`u_back`,`u_eye`,`u_turn`,`u_from`,`u_level`,`u_exposure`,`u_tonemap`]);let a=V&&T(n);a&&(tn(),P.useProgram(V.program),L.i(V.at.u_from,Ft),L.m4(V.at.u_back,a),L.m3(V.at.u_eye,[r[0],r[1],r[2],r[4],r[5],r[6],r[8],r[9],r[10]]),L.m3(V.at.u_turn,t.probe.turn),L.f(V.at.u_level,t.blur*(e.levels-2)),L.f(V.at.u_exposure,t.probe.exposure),L.i(V.at.u_tonemap,i),P.drawArrays(P.TRIANGLES,0,3),P.useProgram(I.program))}function mn([e,t,n],r){let i=e=>.585122381*Math.sqrt(e)+.783140355*e**.25-.368262736*e**.125,a=e=>(e*(.15*e+.05)+.004)/(e*(.15*e+.5)+.06)-.02/.3,o=e=>r===1?i(e):r===2?i(Math.min(1,Math.max(0,e*(2.51*e+.03)/(e*(2.43*e+.59)+.14)))):r===3?(e=Math.max(0,e-.004),e*(6.2*e+.5)/(e*(6.2*e+1.7)+.06)):r===4?i(a(e*2)/a(11.2)):e;return[o(e),o(t),o(n)]}var H=null;function hn(e,t,n,r){return n=Math.min(n,P.getParameter(P.MAX_SAMPLES)),n<2?null:(H??={frame:P.createFramebuffer(),color:P.createRenderbuffer(),depth:P.createRenderbuffer()},(H.width!==e||H.height!==t||H.samples!==n||H.format!==r)&&(Object.assign(H,{width:e,height:t,samples:n,format:r}),P.bindRenderbuffer(P.RENDERBUFFER,H.color),P.renderbufferStorageMultisample(P.RENDERBUFFER,n,r,e,t),P.bindRenderbuffer(P.RENDERBUFFER,H.depth),P.renderbufferStorageMultisample(P.RENDERBUFFER,n,P.DEPTH_COMPONENT24,e,t),P.bindFramebuffer(P.FRAMEBUFFER,H.frame),P.framebufferRenderbuffer(P.FRAMEBUFFER,P.COLOR_ATTACHMENT0,P.RENDERBUFFER,H.color),P.framebufferRenderbuffer(P.FRAMEBUFFER,P.DEPTH_ATTACHMENT,P.RENDERBUFFER,H.depth)),H.frame)}var U=null;function gn(e,t){return P.getExtension(`EXT_color_buffer_float`)?(U??={frame:P.createFramebuffer(),color:P.createTexture(),depth:P.createTexture()},(U.width!==e||U.height!==t)&&(Object.assign(U,{width:e,height:t}),P.bindTexture(P.TEXTURE_2D,U.color),P.texImage2D(P.TEXTURE_2D,0,P.RGBA16F,e,t,0,P.RGBA,P.HALF_FLOAT,null),P.texParameteri(P.TEXTURE_2D,P.TEXTURE_MIN_FILTER,P.LINEAR),P.texParameteri(P.TEXTURE_2D,P.TEXTURE_MAG_FILTER,P.LINEAR),P.texParameteri(P.TEXTURE_2D,P.TEXTURE_WRAP_S,P.CLAMP_TO_EDGE),P.texParameteri(P.TEXTURE_2D,P.TEXTURE_WRAP_T,P.CLAMP_TO_EDGE),P.bindTexture(P.TEXTURE_2D,U.depth),P.texImage2D(P.TEXTURE_2D,0,P.DEPTH_COMPONENT24,e,t,0,P.DEPTH_COMPONENT,P.UNSIGNED_INT,null),P.texParameteri(P.TEXTURE_2D,P.TEXTURE_MIN_FILTER,P.NEAREST),P.texParameteri(P.TEXTURE_2D,P.TEXTURE_MAG_FILTER,P.NEAREST),P.texParameteri(P.TEXTURE_2D,P.TEXTURE_WRAP_S,P.CLAMP_TO_EDGE),P.texParameteri(P.TEXTURE_2D,P.TEXTURE_WRAP_T,P.CLAMP_TO_EDGE),P.bindTexture(P.TEXTURE_2D,null),P.bindFramebuffer(P.FRAMEBUFFER,U.frame),P.framebufferTexture2D(P.FRAMEBUFFER,P.COLOR_ATTACHMENT0,P.TEXTURE_2D,U.color,0),P.framebufferTexture2D(P.FRAMEBUFFER,P.DEPTH_ATTACHMENT,P.TEXTURE_2D,U.depth,0)),U.frame):null}var W=null;function _n(e,t){W??=R(vt,yt,[`u_from`,`u_tonemap`,`u_grade`,`u_fine`,`u_adjust`,`u_vignette`,`u_vignetting`]),W&&(tn(),P.bindFramebuffer(P.FRAMEBUFFER,null),P.useProgram(W.program),P.bindTexture(P.TEXTURE_2D,t),L.i(W.at.u_from,0),L.i(W.at.u_tonemap,e.tonemap),L.f4(W.at.u_grade,[e.exposure,e.white,e.sharpness,0]),L.i2(W.at.u_fine,[+!!e.smooth,+!!e.dither]),L.f4(W.at.u_adjust,[+!!e.adjust,...e.adjust??[1,1,1]]),L.f4(W.at.u_vignette,[...e.vignette?.slice(0,3)??[0,0,0],+!!e.vignette]),L.f2(W.at.u_vignetting,[e.vignette?.[3]??0,e.vignette?.[4]??0]),P.drawArrays(P.TRIANGLES,0,3),P.bindTexture(P.TEXTURE_2D,null),P.depthMask(!0),P.useProgram(I.program))}var G=null;function vn(e,t){if(G?.width===e&&G.height===t)return G;G&&(P.deleteTexture(G.color),P.deleteTexture(G.depth),P.deleteFramebuffer(G.frame));let n=(n,r,i,a)=>{let o=P.createTexture();return P.bindTexture(P.TEXTURE_2D,o),P.texStorage2D(P.TEXTURE_2D,r,n,e,t),P.texParameteri(P.TEXTURE_2D,P.TEXTURE_MIN_FILTER,i),P.texParameteri(P.TEXTURE_2D,P.TEXTURE_MAG_FILTER,i),P.texParameteri(P.TEXTURE_2D,P.TEXTURE_WRAP_S,a),P.texParameteri(P.TEXTURE_2D,P.TEXTURE_WRAP_T,a),o},r=n(bt?P.RGBA16F:P.RGBA8,Math.floor(Math.log2(Math.max(e,t)))+1,P.LINEAR,P.REPEAT),i=n(P.DEPTH_COMPONENT24,1,P.NEAREST,P.CLAMP_TO_EDGE);P.bindTexture(P.TEXTURE_2D,null);let a=P.createFramebuffer();return P.bindFramebuffer(P.FRAMEBUFFER,a),P.framebufferTexture2D(P.FRAMEBUFFER,P.COLOR_ATTACHMENT0,P.TEXTURE_2D,r,0),P.framebufferTexture2D(P.FRAMEBUFFER,P.DEPTH_ATTACHMENT,P.TEXTURE_2D,i,0),G={width:e,height:t,color:r,depth:i,frame:a}}var yn=null;function bn(e){yn??=P.createTexture(),P.activeTexture(P.TEXTURE1),P.bindTexture(P.TEXTURE_2D,yn),P.pixelStorei(P.UNPACK_FLIP_Y_WEBGL,!1),P.texImage2D(P.TEXTURE_2D,0,P.RGBA32F,e.width,e.width,0,P.RGBA,P.FLOAT,e.data),P.pixelStorei(P.UNPACK_FLIP_Y_WEBGL,!0),P.texParameteri(P.TEXTURE_2D,P.TEXTURE_MIN_FILTER,P.NEAREST),P.texParameteri(P.TEXTURE_2D,P.TEXTURE_MAG_FILTER,P.NEAREST),P.activeTexture(P.TEXTURE0)}var xn=20,Sn=xn/4,Cn=new WeakMap,wn=null;function Tn(e){let t=e.fresh?wn??=P.createBuffer():Cn.get(e.data),n=e.fresh||!t;t||Cn.set(e.data,t=P.createBuffer()),P.bindBuffer(P.ARRAY_BUFFER,t),n&&P.bufferData(P.ARRAY_BUFFER,e.data,e.fresh?P.DYNAMIC_DRAW:P.STATIC_DRAW);for(let e=0;e<Sn;e++)P.enableVertexAttribArray(9+e),P.vertexAttribPointer(9+e,4,P.FLOAT,!1,80,e*16),P.vertexAttribDivisor(9+e,1)}function En(e,t,n){let r=Array.from({length:t},(t,r)=>{let i=r*xn;return[e[i+3]*n[0]+e[i+7]*n[1]+e[i+11]*n[2],i]}).sort((e,t)=>t[0]-e[0]),i=new Float32Array(t*xn);return r.forEach(([,t],n)=>i.set(e.subarray(t,t+xn),n*xn)),i}var Dn=[1,0,0,0,1,0,0,0,1],On=[[0,0],[0,1],[1,0],[1,1]],kn=new Float32Array(Mt.length*3),An=new Float32Array(Mt.length*9),K=null;function jn(e){if(e===K)return;K=e;let t=e.slice(0,rt),n=[0,0,0];for(let t of e)for(let e=0;e<3;e++)n[e]+=t.ambient[e];L.f3(F.u_ambient,n),L.i(F.u_count,t.length),t.length&&(L.f3(F.u_lightColor,t.flatMap(e=>e.color)),L.f4(F.u_lightPlace,t.flatMap(e=>[...e.position,e.kind])),L.f3(F.u_lightWay,t.flatMap(e=>e.direction)),L.f3(F.u_lightFade,t.flatMap(e=>e.fade)),L.f2(F.u_lightCone,t.flatMap(e=>[e.cone,e.inner])))}var q=null;function Mn(){L.f4(F.u_probing,q.probing),L.m3(F.u_probeTurn,q.probeTurn),L.f3(F.u_eye,q.eye),L.f4(F.u_fog,q.fog),L.f4(F.u_fogDepth,q.fogDepth),L.f4(F.u_fogHeight,q.fogHeight),L.f2(F.u_fogLet,q.fogLet),L.f(F.u_far,q.far),L.i(F.u_tonemap,q.tonemap),`u_view`in F&&(L.m4(F.u_view,q.view),L.m4(F.u_projection,q.projection),L.m4(F.u_seen,q.seen),L.m4(F.u_unprojected,q.unprojected),L.f3(F.u_looking,q.looking),L.f2(F.u_clips,q.clips))}var Nn=[`u_view`,`u_projection`,`u_seen`,`u_unprojected`,`u_looking`,`u_clips`,`u_screen`,`u_depth`,`u_white`],Pn=13,Fn=14,In=15,Ln=17,Rn=[0,0,1,768,769,774,775,770,771,772,773,32769,32770,32771,32772,776],zn=new Map;function Bn(...e){let t=e.join(` `),n=zn.get(t);return n||(zn.set(t,n=P.createTexture()),P.bindTexture(P.TEXTURE_2D,n),P.texImage2D(P.TEXTURE_2D,0,P.RGBA,1,1,0,P.RGBA,P.UNSIGNED_BYTE,new Uint8Array(e)),P.texParameteri(P.TEXTURE_2D,P.TEXTURE_MIN_FILTER,P.NEAREST),P.texParameteri(P.TEXTURE_2D,P.TEXTURE_MAG_FILTER,P.NEAREST)),n}function J(e,t){P.activeTexture(P.TEXTURE0+e),P.bindTexture(P.TEXTURE_2D,t),P.activeTexture(P.TEXTURE0)}var Vn=new WeakMap;function Hn(e){let t=Vn.get(e);if(t!==void 0)return t;let{vertex:n,fragment:r}=ye({vertex:ot,fragment:st},e),i=R(n,r,[]);if(t=null,i){let n=e=>P.getUniformLocation(i.program,e);t={program:i.program,at:Object.fromEntries([...ct,...Nn].map(e=>[e,n(`qt_${e}`)])),own:new Map,told:null,shining:null},P.useProgram(t.program),L.i(t.at.u_map,0),L.i(t.at.u_bones,1),L.i(t.at.u_morphed,It),L.i(t.at.u_probe,Ft),L.i(t.at.u_mirror,Lt),Nt.forEach((e,n)=>e&&L.i(t.at[e],Pt[n])),L.i(t.at.u_screen,Pn),L.i(t.at.u_depth,Fn),L.i(t.at.u_white,In),e.samplers.forEach((e,t)=>L.i(n(e),Ln+t)),P.useProgram(I.program),J(In,Bn(255,255,255,255))}return Vn.set(e,t),t}function Un(e,t){let n=Ln;for(let{name:r,type:i,value:a}of t){if(i===`sampler2D`){a?qt(a,n++):J(n++,Bn(0,0,0,255));continue}let t=e.own.get(r);t===void 0&&e.own.set(r,t=P.getUniformLocation(e.program,r)),t&&(i===`float`?L.f(t,a):i===`int`||i===`bool`?L.i(t,a):i===`vec2`?L.f2(t,a):i===`vec3`?L.f3(t,a):i===`vec4`?L.f4(t,a):i===`mat4`&&L.m4(t,a))}}function Wn(e){let{custom:t}=e.material;if(P.depthMask(e.hides),!t)return Yn(e);let n=Hn(t.source);if(!n)return;let r=K;P.useProgram(n.program),F=n.at,n.told!==q&&(n.told=q,n.shining=null,Mn()),K=n.shining,Un(n,t.uniforms),t.blend?(P.enable(P.BLEND),P.blendFuncSeparate(...t.blend.map(e=>Rn[e]))):P.disable(P.BLEND),Yn(e),n.shining=K,K=r,F=I.at,P.useProgram(I.program)}var Gn=null,Kn=null,qn=null,Jn=new Float32Array(9);function Yn(e){let{shape:t,subset:n,world:r,material:i,opacity:a}=e,o=Ht(t);jn(e.lights),P.bindVertexArray(o.array),L.m4(F.u_all,e.all),L.m4(F.u_world,r),L.m3(F.u_facing,e.bones?Dn:te(Jn,r));let s=!!e.bones&&o.jointed;L.i(F.u_skinned,+!!s),s&&bn(e.bones);let{morphs:c}=o;if(L.i(F.u_morphs,c?c.count:0),c!==Gn&&(Gn=c,P.activeTexture(P.TEXTURE0+It),P.bindTexture(P.TEXTURE_2D_ARRAY,c?.texture??null),P.activeTexture(P.TEXTURE0)),c){let t=new Float32Array(zt);(e.weights??[]).slice(0,c.count).forEach((e,n)=>t[n]=e),L.i4(F.u_morphAt,c.at),L.fv(F.u_morphBy,t)}L.f(F.u_opacity,a*i.opacity),(i!==Kn||F!==qn)&&(Kn=i,qn=F,Zn(i));let{instances:l}=e;L.i(F.u_instanced,+!!l),l&&L.m4(F.u_above,l.above),L.i(F.u_colors,i.colors&&o.colors||l?1:0),L.i(F.u_solid,i.solid||l&&!e.sheer?1:0),L.i(F.u_framed,+!!o.framed);let{mirror:u}=e,d=u&&Sr.get(u.key)?.cube||Rt;L.f2(F.u_mirroring,On[(d===Rt?0:2)+ +!!u?.parallax]),d!==Rt&&(L.f3(F.u_mirrorAt,u.at),L.f3(F.u_mirrorMin,u.min),L.f3(F.u_mirrorMax,u.max)),d!==Cr&&(Cr=d,P.activeTexture(P.TEXTURE0+Lt),P.bindTexture(P.TEXTURE_CUBE_MAP,d),P.activeTexture(P.TEXTURE0));let f=!i.map&&!i.maps;f&&F.bare||(F.bare=f,Xn(i),L.f3(F.u_reads,kn),L.m3(F.u_places,An));let p=t.winding!==1!==ie(e.placed??r);if(P.frontFace(p?P.CCW:P.CW),i.cull===3?P.disable(P.CULL_FACE):(P.enable(P.CULL_FACE),P.cullFace(i.cull===2?P.FRONT:P.BACK)),!l)o.kind?P.drawElements(o.mode,n.count,o.kind,n.offset*o.size):P.drawArrays(o.mode,n.offset,n.count);else{Tn(l),o.kind?P.drawElementsInstanced(o.mode,n.count,o.kind,n.offset*o.size,l.count):P.drawArraysInstanced(o.mode,n.offset,n.count,l.count);for(let e=0;e<Sn;e++)P.disableVertexAttribArray(9+e)}}function Xn(e){kn.fill(0),An.fill(0);for(let t=0;t<Mt.length;t++){let n=Mt[t],r=n===`map`?e.map:e.maps?.[n];if(!r)continue;qt(r,Pt[t]);let i=t*3;kn[i]=r.data?.linear?2:1,kn[i+1]=r.channel??0,kn[i+2]=+!!r.index;let a=r.transform,o=t*9;An[o]=a[0],An[o+1]=a[1],An[o+3]=a[4],An[o+4]=a[5],An[o+6]=a[12],An[o+7]=a[13],An[o+8]=1}}function Zn(e){L.f(F.u_point,e.point),L.f4(F.u_color,e.color),L.f3(F.u_emissive,e.emissive),L.i(F.u_lit,+!!e.lit),L.i(F.u_principled,+!!e.principled),L.f(F.u_cutoff,e.cutoff),L.f(F.u_specular,e.specular),L.f(F.u_shine,e.shine??1),L.f(F.u_roughness,e.roughness??0),L.f(F.u_metalness,e.metalness),L.f(F.u_ior,e.ior),L.f(F.u_fresnel,e.fresnel),L.i(F.u_inverted,+!!e.inverted),L.f(F.u_bump,e.bump??1),L.f(F.u_occlusion,e.occlusion??1),L.f(F.u_coat,e.coat??0),L.f(F.u_coatRoughness,e.coatRoughness??0),L.f(F.u_coatBump,e.coatBump??1),L.f3(F.u_coatEdge,e.coatEdge??Qn),L.f3(F.u_tint,e.tint??$n),L.i(F.u_shiny,e.shiny===!1?0:1),L.i(F.u_glint,+!!e.glint),L.f2(F.u_edge,e.edge??er),L.i(F.u_sided,+(e.cull===3))}var Qn=[5,1,0],$n=[1,1,1],er=[1,0];function tr(e,t,n,r,i,a){if(e?.width===t&&e.height===n&&e.format===r&&e.filter===i&&e.wrap===a)return e;e&&(P.deleteTexture(e.texture),P.deleteFramebuffer(e.frame));let o=P.createTexture();P.bindTexture(P.TEXTURE_2D,o),P.texStorage2D(P.TEXTURE_2D,1,r,t,n),P.texParameteri(P.TEXTURE_2D,P.TEXTURE_MIN_FILTER,i),P.texParameteri(P.TEXTURE_2D,P.TEXTURE_MAG_FILTER,i),P.texParameteri(P.TEXTURE_2D,P.TEXTURE_WRAP_S,a),P.texParameteri(P.TEXTURE_2D,P.TEXTURE_WRAP_T,a),P.bindTexture(P.TEXTURE_2D,null);let s=P.createFramebuffer();return P.bindFramebuffer(P.FRAMEBUFFER,s),P.framebufferTexture2D(P.FRAMEBUFFER,P.COLOR_ATTACHMENT0,P.TEXTURE_2D,o,0),{texture:o,frame:s,width:t,height:n,format:r,filter:i,wrap:a}}var nr=[`u_input`,`u_depth`,`u_inputSize`,`u_outputSize`,`u_frame`,`u_clips`,`u_projection`,`u_unprojected`],rr=new WeakMap;function ir(e){let t=rr.get(e);if(t!==void 0)return t;let{vertex:n,fragment:r}=be(e),i=R(n,r,[]);if(t=null,i){let n=e=>P.getUniformLocation(i.program,e);t={program:i.program,at:Object.fromEntries(nr.map(e=>[e,n(`qt_${e}`)])),own:new Map},P.useProgram(t.program),L.i(t.at.u_input,0),L.i(t.at.u_depth,Fn),e.samplers.forEach((e,t)=>L.i(n(e),Ln+t))}return rr.set(e,t),t}var ar=()=>({1:P.RGBA8,2:P.RGBA16F,3:P.RGBA16F,4:P.R8,5:P.R16F,6:P.R16F,7:P.R16F}),or=new WeakMap;function sr(e,{name:t,format:n,filter:r,wrap:i,scale:a},o,s){or.has(e)||or.set(e,new Map);let c=or.get(e),l=tr(c.get(t),Math.max(1,Math.round(o*a)),Math.max(1,Math.round(s*a)),ar()[n]??P.RGBA16F,r===1?P.NEAREST:P.LINEAR,Ut[i]??P.CLAMP_TO_EDGE);return c.set(t,l),l}var cr=null,lr=0,ur=new Map;function dr(e,t,n,r,i,a){cr||(cr=P.createVertexArray(),P.bindVertexArray(cr),P.bindBuffer(P.ARRAY_BUFFER,P.createBuffer()),P.bufferData(P.ARRAY_BUFFER,new Float32Array([-1,-1,0,0,0,1,-1,0,1,0,-1,1,0,0,1,1,1,0,1,1]),P.STATIC_DRAW),P.enableVertexAttribArray(0),P.vertexAttribPointer(0,3,P.FLOAT,!1,20,0),P.enableVertexAttribArray(1),P.vertexAttribPointer(1,2,P.FLOAT,!1,20,12)),tn(),P.bindVertexArray(cr),lr++;let o=i.projection??k,s=T(o)??k;J(Fn,e.some(({passes:e})=>e.some(({source:e})=>e.depth))?U.depth:Bn(0,0,0,255));let c={texture:t,width:n,height:r,format:P.RGBA16F},l=0,u=0;for(let{uniforms:t,passes:d}of e){let e=ar()[d.findLast(({output:e})=>!e)?.format]??c.format,f=`${l} ${e}`,p=tr(ur.get(f),n,r,e,P.LINEAR,P.CLAMP_TO_EDGE);ur.set(f,p);let m=!1;for(let{source:e,reads:l,set:f,output:h}of d){let d=ir(e);if(!d)continue;let g=h?sr(a,h,n,r):p;P.useProgram(d.program),Un(d,t),Un(d,f),u=Math.max(u,e.samplers.length);let _=c;for(let{buffer:t,sampler:i}of l){let o=t?sr(a,t,n,r):c,s=e.samplers.indexOf(i);o!==g&&(i?s>=0&&J(Ln+s,o.texture):_=o)}P.bindFramebuffer(P.FRAMEBUFFER,g.frame),P.viewport(0,0,g.width,g.height),P.clearColor(0,0,0,1),P.clear(P.COLOR_BUFFER_BIT),P.bindTexture(P.TEXTURE_2D,_.texture),L.f2(d.at.u_inputSize,[_.width,_.height]),L.f2(d.at.u_outputSize,[g.width,g.height]),L.f(d.at.u_frame,lr),L.f2(d.at.u_clips,[i.near??0,i.far??0]),L.m4(d.at.u_projection,o),L.m4(d.at.u_unprojected,s),P.drawArrays(P.TRIANGLE_STRIP,0,4),g===p&&(m=!0)}m&&(c=p,l=1-l)}for(let e=0;e<u;e++)J(Ln+e,null);return J(Fn,null),P.bindTexture(P.TEXTURE_2D,null),P.bindVertexArray(null),P.viewport(0,0,n,r),P.depthMask(!0),P.useProgram(I.program),c.texture}var fr=`#version 300 es
precision highp float;
uniform sampler2D u_from;
in vec2 v_at;
out vec4 fragColor;
${at}
void main() {
    vec4 read = texture(u_from, v_at);
    fragColor = vec4(tonemap(max(read.rgb, vec3(0.0))), read.a);
}
`,pr=null;function mr(e,t){pr??=R(vt,fr,[`u_from`,`u_tonemap`]),pr&&(tn(),P.bindFramebuffer(P.FRAMEBUFFER,null),P.useProgram(pr.program),P.bindTexture(P.TEXTURE_2D,e),L.i(pr.at.u_from,0),L.i(pr.at.u_tonemap,t),P.drawArrays(P.TRIANGLES,0,3),P.bindTexture(P.TEXTURE_2D,null),P.depthMask(!0),P.useProgram(I.program))}var hr=(e,t)=>e.custom?e.custom.through:e.blended||e.blend!==0||t*e.opacity<1||!!e.maps?.opacity||!e.solid&&(e.color[3]<1||!!e.map?.sheer);function gr(e,t,n,r,i,a,o){let s=T(n)??k;return{probing:[+!!t,t?t.levels-1:0,e.probe?.horizon??-1,e.probe?.exposure??0],probeTurn:e.probe?.turn??Dn,eye:n.slice(12,15),fog:e.fog?.color??it,fogDepth:e.fog?.depth??it,fogHeight:e.fog?.height??it,fogLet:e.fog?.through??it.slice(0,2),far:o,tonemap:i,view:s,projection:r,seen:O(r,s),unprojected:T(r)??k,looking:[-n[8],-n[9],-n[10]],clips:[a,o]}}function _r(e,t,{min:n,max:r}){let i=A(t,...n),a=A(t,...r),o=null,s=1/0;for(let t of e){if(i.some((e,n)=>t.min[n]>a[n]||e>t.max[n]))continue;let e=Math.hypot(...i.map((e,n)=>(e+a[n]-t.min[n]-t.max[n])/2));e<s&&(o=t,s=e)}return o}function vr(e,t,{min:n,max:r}){let i=(n[0]+r[0])/2,a=(n[1]+r[1])/2,o=(n[2]+r[2])/2,s=t[0]*i+t[4]*a+t[8]*o+t[12],c=t[1]*i+t[5]*a+t[9]*o+t[13],l=t[2]*i+t[6]*a+t[10]*o+t[14],u=t[3]*i+t[7]*a+t[11]*o+t[15];u!==1&&u!==0&&(s/=u,c/=u,l/=u);let d=e[2]*s+e[6]*c+e[10]*l+e[14],f=e[3]*s+e[7]*c+e[11]*l+e[15];return f===1||f===0?d:d/f}function yr(e,{view:t,seen:n,looking:r},i){let a=[],o=[],s=[],c=i?[]:e.probes??[];for(let l of e.models){if(i&&!l.mirrored)continue;let{shape:u,materials:d,opacity:f,bones:p,weights:m}=l,h=l.bias??0,g=l.lights??e.lights,{instances:_}=l;if(_&&!_.count)continue;let v=p?k:_?.local??l.world,y=_?n:O(n,v),b=_?O(_.above,v):v;if(_?.sorted){let e=S(A(T(l.world)??k,...r));_={..._,data:En(_.data,_.count,e),fresh:!0}}let{subsets:x}=u;for(let e=0;e<x.length;e++){let n=x[e],r=d[Math.min(e,d.length-1)];if(!r||r.waiting)continue;let i=-vr(t,b,n)+Math.sign(h)*h*h,ee=hr(r,f)||!!_?.sheer,S=!!r.custom?.source.screen,C=r.custom?r.custom.depth:r.depth,w=ee&&!S?C===1:C!==2,T=l.mirrors&&c.length?_r(c,b,n):null;(S?o:ee?s:a).push({shape:u,subset:n,world:v,all:y,material:r,opacity:f,distance:i,bones:p,weights:m,lights:g,instances:_,placed:b,sheer:ee,hides:w,mirror:T})}}if(!i)for(let n of e.paints??[])s.push({paint:n,distance:-A(t,...n.at)[2]});return a.sort((e,t)=>e.distance-t.distance),o.sort((e,t)=>t.distance-e.distance),s.sort((e,t)=>t.distance-e.distance),{solid:a,reading:o,clear:s}}function br({solid:e,reading:t,clear:n},r,i){r.depth?P.enable(P.DEPTH_TEST):P.disable(P.DEPTH_TEST),P.depthFunc(P.LEQUAL),P.disable(P.BLEND);for(let t of e)Wn(t);for(let e of t)Wn(e);P.enable(P.BLEND);for(let e of n){if(e.paint){P.depthMask(!1);let t=P.getParameter(P.CURRENT_PROGRAM);e.paint({gl:P,view:i.view,projection:i.projection,tonemap:i.tonemap,bound:qt}),P.useProgram(t);continue}let{blend:t}=e.material;t===1?P.blendFuncSeparate(P.ONE,P.ONE,P.ONE,P.ONE):t===2?P.blendFuncSeparate(P.DST_COLOR,P.ZERO,P.ONE,P.ONE):P.blendFunc(P.ONE,P.ONE_MINUS_SRC_ALPHA),Wn(e),P.enable(P.BLEND)}P.depthMask(!0),P.bindVertexArray(null)}var xr=[[0,0,-1,0,-1,0,-1,0,0],[0,0,1,0,-1,0,1,0,0],[1,0,0,0,0,1,0,-1,0],[1,0,0,0,0,-1,0,1,0],[1,0,0,0,-1,0,0,0,-1],[-1,0,0,0,-1,0,0,0,1]],Sr=new WeakMap,Cr;function wr(e,t,n,r){if(B??=R(lt,pt,en),on??=R(lt,ht,[`u_from`,`u_few[0]`,`u_count`,`u_side`]),!B||!on)return;let{across:i}=e,a=Sr.get(e.key);a&&a.across!==i&&(P.deleteTexture(a.raw),P.deleteTexture(a.cube),P.deleteRenderbuffer(a.depth),P.deleteFramebuffer(a.frame),P.deleteFramebuffer(a.blurring),a=null,Cr=void 0);let o=ce(90,1,1,1e4),s=xr.map(i=>{let a=[i[0],i[1],i[2],0,i[3],i[4],i[5],0,i[6],i[7],i[8],0,...e.at,1],s=gr(n,r,a,o,0,1,1e4);return{told:s,eye:a,...yr(t,s,!0)}}),c=`${e.turn} ${r&&n.sky?1:0} ${s[0].solid.length+s[0].reading.length+s[0].clear.length}`;a&&e.once&&a.there===c||(a||(a={across:i,raw:Qt(i,Math.floor(Math.log2(i))+1),cube:Qt(i,dn),depth:P.createRenderbuffer(),frame:P.createFramebuffer(),blurring:P.createFramebuffer()},P.bindRenderbuffer(P.RENDERBUFFER,a.depth),P.renderbufferStorage(P.RENDERBUFFER,P.DEPTH_COMPONENT24,i,i),P.bindFramebuffer(P.FRAMEBUFFER,a.frame),P.framebufferRenderbuffer(P.FRAMEBUFFER,P.DEPTH_ATTACHMENT,P.RENDERBUFFER,a.depth),Sr.set(e.key,a)),a.there=c,J(Pn,Bn(0,0,0,255)),J(Fn,Bn(0,0,0,255)),s.forEach(({told:t,eye:s,...c},l)=>{P.bindFramebuffer(P.FRAMEBUFFER,a.frame),P.framebufferTexture2D(P.FRAMEBUFFER,P.COLOR_ATTACHMENT0,P.TEXTURE_CUBE_MAP_POSITIVE_X+l,a.raw,0),P.viewport(0,0,i,i),P.depthMask(!0),P.clearColor(...e.clear),P.clear(P.COLOR_BUFFER_BIT|P.DEPTH_BUFFER_BIT),r&&n.sky&&pn(r,n,o,s,0),q=t,Mn(),K=null,br(c,n,t)}),tn(),P.activeTexture(P.TEXTURE0+z),P.bindTexture(P.TEXTURE_CUBE_MAP,a.raw),P.generateMipmap(P.TEXTURE_CUBE_MAP),P.bindFramebuffer(P.FRAMEBUFFER,a.blurring),cn(a.raw,a.cube,i,dn),P.activeTexture(P.TEXTURE0),P.depthMask(!0),P.useProgram(I.program))}function Tr(e,t,n,r=0){let i=window.devicePixelRatio||1,a=Math.round(e.width*i),o=Math.round(e.height*i);if(a<=0||o<=0||!Ot())return t.width=t.height=0,!1;if(P.isContextLost())return!1;N.width!==a&&(N.width=a),N.height!==o&&(N.height=o),Kt++,Kn=null;let{environment:s}=e,c=s.probe?fn(s.probe.map):null,l=s.grade&&gn(a,o)?s.grade:null,u=s.effects?.length&&gn(a,o)?s.effects:null,d=!!(l||u),f=d&&s.tonemap!==0?-1:s.tonemap,p=hn(a,o,s.samples,d?P.RGBA16F:P.RGBA8);P.bindFramebuffer(P.FRAMEBUFFER,p??(d?U.frame:null)),P.viewport(0,0,a,o),P.depthMask(!0);let[m,h,g,_]=s.clear;if(P.clearColor(...mn([m,h,g],f).map(e=>e*_),_),P.clear(P.COLOR_BUFFER_BIT|P.DEPTH_BUFFER_BIT),P.activeTexture(P.TEXTURE0+Ft),P.bindTexture(P.TEXTURE_CUBE_MAP,c?.cube??Rt),P.activeTexture(P.TEXTURE0),e.camera){let t=D(e.camera);c&&s.sky&&pn(c,s,e.projection,t,f);let n=gr(s,c,t,e.projection,f,e.near??0,e.far??0),r=yr(e,n,!1),{solid:i}=r,l=[...i,...r.reading,...r.clear],u=new Set(l.map(({mirror:e})=>e).filter(Boolean));if(u.size){for(let t of u)wr(t,e,s,c);P.bindFramebuffer(P.FRAMEBUFFER,p??(d?U.frame:null)),P.viewport(0,0,a,o)}q=n,Mn(),K=null;let v=l.filter(({material:e})=>e?.custom?.source.screen||e?.custom?.source.depth),y=v.length?vn(a,o):null;if(y){J(Pn,Bn(0,0,0,255)),J(Fn,Bn(0,0,0,255)),P.bindFramebuffer(P.FRAMEBUFFER,y.frame),P.depthMask(!0),P.clearColor(m*_,h*_,g*_,_),P.clear(P.COLOR_BUFFER_BIT|P.DEPTH_BUFFER_BIT),c&&s.sky&&pn(c,s,e.projection,t,-1),q={...n,tonemap:-1},Mn(),K=null,s.depth?P.enable(P.DEPTH_TEST):P.disable(P.DEPTH_TEST),P.depthFunc(P.LEQUAL),P.disable(P.BLEND);for(let e of i)Wn(e);P.depthMask(!0),P.bindFramebuffer(P.FRAMEBUFFER,p??(d?U.frame:null));let r=v.some(({material:e})=>e.custom.source.mips);P.activeTexture(P.TEXTURE0+Fn),P.bindTexture(P.TEXTURE_2D,y.depth),P.activeTexture(P.TEXTURE0+Pn),P.bindTexture(P.TEXTURE_2D,y.color),r&&P.generateMipmap(P.TEXTURE_2D),P.texParameteri(P.TEXTURE_2D,P.TEXTURE_MIN_FILTER,r?P.LINEAR_MIPMAP_LINEAR:P.LINEAR),P.activeTexture(P.TEXTURE0),q=n,Mn(),K=null}br(r,s,n)}p&&(P.bindFramebuffer(P.READ_FRAMEBUFFER,p),P.bindFramebuffer(P.DRAW_FRAMEBUFFER,d?U.frame:null),P.blitFramebuffer(0,0,a,o,0,0,a,o,P.COLOR_BUFFER_BIT|(u?P.DEPTH_BUFFER_BIT:0),P.NEAREST),P.bindFramebuffer(P.FRAMEBUFFER,null));let v=u?dr(u,U.color,a,o,e,t):d?U.color:null;return l?_n(l,v):u&&mr(v,s.tonemap),r&&Zt(t,a,o,r),!P.isContextLost()&&(n.transferFromImageBitmap(N.transferToImageBitmap()),!0)}function Er(){let e=0,t=!1;return{wait:t=>e-t>1?e-t:0,drew(n,r){let i=r-n;e=t&&i>Dr?r+Math.min(i,Or):0,t=i>Dr}}}var Dr=50,Or=1e3,kr=8,Ar=(e,t,n=null)=>Math.min(t,n==null?e+kr:Math.max(e,n)),jr=(e,t)=>t-e>kr,Mr=new URLSearchParams(globalThis.location?.search??``).get(`view3d`),Nr=()=>Ir()??(globalThis.navigator?.gpu&&Oe()?`wgpu`:`js`),Pr=()=>void 0,Fr=()=>{let e=Pr();return e&&(e===`js`||Oe())?e:void 0},Ir=()=>Mr??Fr(),Lr=null;function Rr(){return Lr??=Promise.resolve(globalThis.navigator?.gpu?.requestAdapter()).then(e=>!!e).catch(()=>!1),Lr}var zr=Object.assign({}),Br=()=>!Ir()&&!!zr[`./wgpu/ljos_web_3d.js`]&&typeof globalThis.WebGL2RenderingContext==`function`&&Oe();async function Vr(e){if(e.ok)return e.headers.get(`content-type`)?.split(`;`)[0].trim()===`application/wasm`?WebAssembly.compileStreaming(e):WebAssembly.compile(await e.arrayBuffer())}var Hr=null;function Ur(e){if(Hr||Nr()!==`wgpu`)return;let t=zr[`./wgpu/ljos_web_3d.js`];if(!t||!e)return;let n=e=>e?ge(e).then(Vr):void 0,r=()=>(t().catch(()=>{}),j(()=>import(`./drawn-DzNE59Mx.js`),__vite__mapDeps([0,1,2,3,4,5,6,7,8,9,10,11,12]),import.meta.url).catch(()=>{}),typeof e==`string`?n(e):e.then(n));Hr=(Ir()?r():Rr().then(e=>e?r():void 0)).catch(()=>void 0)}function Wr(){return Hr??Promise.resolve(void 0)}var Gr=Object.assign({}),Kr=null,qr=null,Jr=null;async function Yr(){let e=Gr[`./wgpu/ljos_web_3d.js`];if(!e)throw Error(`View3D: the renderer is not built (mise run build:wasm-3d)`);({drawnModels:qr}=await j(()=>import(`./drawn-DzNE59Mx.js`),__vite__mapDeps([0,1,2,3,4,5,6,7,8,9,10,11,12]),import.meta.url));let t=await e(),n=await Wr();({memory:Jr}=await t.default(n&&{module_or_path:n})),t.onPanic(()=>ei=!0),Y=t.propNames(),Kr=t}var Y=null,X=null,Xr=new Set;function Zr(e){if(!(e instanceof WebAssembly.RuntimeError))return!1;if(!X){X=`the renderer stopped: ${e}`,console.error(`View3D: ${X}`);for(let e of Xr)e()}return!0}function Z(e,t){if(X)return t;try{return e()}catch(e){if(Zr(e))return t;throw e}}var Qr=Promise.resolve(),$r=null,ei=!1;async function ti(e,t){let n,r=new Promise((e,t)=>n=t),i=e=>{let{error:t}=e;t instanceof WebAssembly.RuntimeError&&(ei||/ljos_web_3d/.test(t.stack))&&(e.preventDefault(),$r=`the renderer trapped as it made a view: ${t}`,n(Error($r)))};addEventListener(`error`,i);try{return await Promise.race([Kr.View3d.create(e,t),r])}finally{removeEventListener(`error`,i)}}var ni=4294967295,ri=[`number`,`boolean`,`color`,`vector`,`quaternion`,`url`,`object`,`objects`,`slots`,`authored`,`matrices`,`snippets`,`passes`,`table`,`arrivals`,`pictureId`,`geometryId`,`tableId`],Q=Object.fromEntries(ri.map((e,t)=>[e,t])),ii=65536,ai=Symbol(`threw`),oi=(e,t)=>{if(Object.is(e,t))return e!==ai;if(!ArrayBuffer.isView(e)||!ArrayBuffer.isView(t)||e.constructor!==t.constructor||e.length!==t.length)return!1;for(let n=0;n<e.length;n++)if(!Object.is(e[n],t[n]))return!1;return!0},si=(e,t)=>[`x`,`y`,`z`].some(n=>l(t,`${e}$${n}`)?.explicit()),ci=(e,t)=>!!l(e,t)?.explicit()||si(t,e),li=e=>e&&typeof e.length==`number`&&typeof e!=`string`&&!e.$type,ui=e=>e==null?[]:li(e)?Array.from(e):[e],di=new WeakMap,fi=0;function pi(e){let t=di.get(e);return t===void 0&&di.set(e,t=++fi),t}function mi(e){let t=e.naturalWidth??e.videoWidth??e.width,n=e.naturalHeight??e.videoHeight??e.height,r=new OffscreenCanvas(t,n).getContext(`2d`,{willReadFrequently:!0});return r.drawImage(e,0,0),{width:t,height:n,pixels:new Uint8Array(r.getImageData(0,0,t,n).data.buffer)}}var hi=new WeakMap;function gi(e){let t=hi.get(e);return t||hi.set(e,t=mi(e)),t}var _i=new WeakMap;function vi(e){let t=_i.get(e);if(!t){let{width:n,height:r,pixels:i}=e,a=new Uint8Array(i.length);for(let e=0;e<r;e++)a.set(i.subarray(e*n*4,(e+1)*n*4),(r-1-e)*n*4);_i.set(e,t={width:n,height:r,pixels:a})}return t}var yi=e=>typeof e==`number`?[e]:e,bi=({name:e,type:t,value:n})=>({name:e,type:t,value:Float32Array.from(yi(n))}),xi=e=>e.filter(({type:e})=>e!==`sampler2D`).map(bi),Si=e=>e.$type.chain.some(e=>e.typeName===`SceneEffectEnvironment`);function Ci(e){let t=new Uint8Array(e.reduce((e,t)=>e+t.byteLength,0)),n=0;for(let r of e)t.set(new Uint8Array(r.buffer,r.byteOffset,r.byteLength),n),n+=r.byteLength;return t}var wi=class{constructor(e,t,n,r,i){this.view=e,this.setArrivals=t,this.count=n,this.ask=r,this.lose=i,this.handles=new Map([[e,0]]),this.objectsBy=new Map([[0,e]]),this.pixelReads=new WeakMap,this.reading=0,this.next=1,this.asked=new Map,this.grown=new Set,this.unsteady=new Set,this.crossed=0,this.again=!1,this.unmet=new WeakMap}note(e,t,n=0){if(this.again)return;this.crossed++;let r=this.asked.get(e);r||this.asked.set(e,r=new Set);let i=t*ii+n;r.has(i)||(r.add(i),this.grown.add(e))}readAgain(e){let t=this.asked.get(e),n=new Map;if(!t)return n;this.again=!0;try{for(let r of t)try{n.set(r,this[ri[Math.floor(r/ii)]](e,r%ii))}catch{n.set(r,ai)}}finally{this.again=!1}return n}handle(e){let t=this.handles.get(e);return t!==void 0||(t=this.unmet.get(e),t===void 0&&(t=this.next++,this.again&&this.unmet.set(e,t)),this.again)||(this.unmet.delete(e),this.handles.set(e,t),this.objectsBy.set(t,e)),t}drop(e){let t=this.objectsBy.get(e);this.objectsBy.delete(e),this.handles.delete(t),this.asked.delete(e),this.grown.delete(e),this.unsteady.delete(e)}chain(e){let t=this.objectsBy.get(e),n=t.$type.chain.map(e=>e.typeName);return t.$drawnAs&&n.push(t.$drawnAs),n.includes(`SceneEffectEnvironment`)?[...n,`ExtendedSceneEnvironment`]:n}number(e,t){this.note(e,Q.number,t);let n=this.objectsBy.get(e),r=Y[t],i=n.$told;if(i&&r in i)return Number(i[r]);if(r===`x`||r===`y`||r===`z`)return!l(n,r)?.explicit()&&!ci(n,`position`)?void 0:Number(n[r]);if(r===`refreshTurn`)return n.$asked?.[0]()??0;if(Si(n))return r in n?Number(n[r]):void 0;let a=l(n,r);if(!a?.explicit())return;let o=Number(a.get());return Number.isNaN(o)?void 0:o}boolean(e,t){this.note(e,Q.boolean,t);let n=this.objectsBy.get(e);if(Si(n))return Y[t]in n?!!n[Y[t]]:void 0;let r=l(n,Y[t]);return r?.explicit()?!!r.get():void 0}color(e,t){this.note(e,Q.color,t);let n=this.objectsBy.get(e);if(Si(n)){if(!(Y[t]in n))return;let{r:e,g:i,b:a,a:o}=r(n[Y[t]]);return Float32Array.of(e,i,a,o)}let i=l(n,Y[t]);if(!i?.explicit())return;let{r:a,g:o,b:s,a:c}=r(i.get());return Float32Array.of(a,o,s,c)}vector(e,t){this.note(e,Q.vector,t);let n=this.objectsBy.get(e),r=Y[t];if(r===`position`||!ci(n,r))return;let{x:i,y:a,z:o}=n[r];return Float32Array.of(i,a,o)}quaternion(e,t){this.note(e,Q.quaternion,t);let n=l(this.objectsBy.get(e),Y[t]);if(!n?.explicit())return;let{x:r,y:i,z:a,scalar:o}=n.get();return Float32Array.of(r,i,a,o)}url(e,t){this.note(e,Q.url,t);let n=l(this.objectsBy.get(e),Y[t]);if(!n?.explicit())return;let r=n.get();return r==null?void 0:String(r)}object(e,t){this.note(e,Q.object,t);let n=l(this.objectsBy.get(e),Y[t])?.get();return n?.$type?this.handle(n):void 0}objects(e,t){this.note(e,Q.objects,t);let n=this.objectsBy.get(e),r=Y[t],i;return i=r===`data`&&n===this.view?C(n.$scene):r===`data`&&n.$particles?[...C(n),...qr(n,this,()=>this.view.environment?.tonemapMode??1,()=>this.eye())]:r===`data`&&n.$spatial!==void 0?C(n):ui(l(n,r)?.get()),Uint32Array.from(i.filter(e=>e?.$type).map(e=>this.handle(e)))}eye(){let e=t=>{for(let n of t){let t=n.$projection?n:e(C(n));if(t)return t}return null};return(this.view.camera??e(C(this.view.$scene)))?.$world()??null}slots(e,t){this.note(e,Q.slots,t);let n=ui(l(this.objectsBy.get(e),Y[t])?.get());return Uint32Array.from(n.map(e=>e?.$type?this.handle(e):ni))}authored(e,t){return this.note(e,Q.authored,t),ci(this.objectsBy.get(e),Y[t])}matrices(e,t){this.note(e,Q.matrices,t);let n=ui(l(this.objectsBy.get(e),Y[t])?.get());return Float32Array.from(n.flatMap(e=>e?[e.m11,e.m21,e.m31,e.m41,e.m12,e.m22,e.m32,e.m42,e.m13,e.m23,e.m33,e.m43,e.m14,e.m24,e.m34,e.m44]:[1,0,0,0,0,1,0,0,0,0,1,0,0,0,0,1]))}shown(e,t=this.objectsBy.get(e).$texture?.()){if(!t||t.view&&!t.element.$drawn)return null;if(!t.data&&!t.view&&t.element){let{element:e}=t,n=e.naturalWidth??e.videoWidth??e.width,r=e.naturalHeight??e.videoHeight??e.height;if(!n||!r)return null}return t.data||t.element?t:null}pictureId(e){this.note(e,Q.pictureId);let t=this.objectsBy.get(e).$texture?.();!this.again&&(t?.live||t?.view)&&this.unsteady.add(e);let n=this.shown(e,t);if(n)return n.view?pi(n.down?vi(n.element.$drawn):n.element.$drawn):n.live?pi(this.liveRead(n.element)):pi(n.data??n.element)}liveRead(e){let t=this.pixelReads.get(e);if(t?.reading===this.reading)return t;let n={...mi(e),reading:this.reading};return this.pixelReads.set(e,n),n}picture(e){let t=this.shown(e);if(!t)return;let{data:n}=t;if(n){let{width:e,height:r,pixels:i,format:a}=n,o=n.baked&&n.sides===6?n.levels?.map(Ci):void 0;return{width:e,height:r,depth:n.depth??0,pixels:new Uint8Array(i.buffer,i.byteOffset,i.byteLength),format:pe[a],opaque:!t.sheer,baked:o}}return t.view?{...t.down?vi(t.element.$drawn):t.element.$drawn,opaque:!t.sheer}:t.live?{...this.liveRead(t.element),opaque:!t.sheer}:{...gi(t.element),opaque:!t.sheer}}geometryId(e){this.note(e,Q.geometryId);let t=this.objectsBy.get(e).$held?.();return t?.stride>0?pi(t):void 0}geometry(e){return this.objectsBy.get(e).$held?.()}tableId(e){this.note(e,Q.tableId);let t=this.objectsBy.get(e).$table?.();return t?pi(t.data):void 0}table(e){return this.note(e,Q.table),this.objectsBy.get(e).$table?.()}samplers(e,t){return t.filter(({type:e})=>e===`sampler2D`).map(({name:t})=>{let n=e[t],r=n?.enabled?n.texture:null;return{name:t,texture:r?.$type?this.handle(r):ni}})}snippets(e){this.note(e,Q.snippets);let t=this.objectsBy.get(e),n=(e,n)=>String(e??``)?ve(e,t):String(n??``),r=n(t.vertexShader,t.__vertexShaderCode),i=n(t.fragmentShader,t.__fragmentShaderCode),{uniforms:a,waiting:o}=xe(t,ke);if(!(r===null||i===null||o))return{vertex:r,fragment:i,shaded:t.shadingMode!==0,uniforms:xi(a),textures:this.samplers(t,a),sourceBlend:t.sourceBlend,sourceAlphaBlend:t.sourceAlphaBlend,destinationAlphaBlend:t.destinationAlphaBlend,destinationBlend:t.destinationBlend,depthDraw:t.depthDrawMode,cullMode:t.cullMode}}passes(e){this.note(e,Q.passes);let t=this.objectsBy.get(e),{uniforms:n,passes:r,waiting:i}=t.$passes();if(i)return;let a=[],o=e=>{let t=a.findIndex(({name:t})=>t===e.name);return t<0&&(t=a.push(e)-1),t};return{uniforms:xi(n),textures:this.samplers(t,n),passes:r.map(e=>{let t=e.reads.filter(({buffer:e})=>e),n=t.find(({sampler:e})=>!e);return{vertex:e.source.vertex,fragment:e.source.fragment,set:xi(e.set),reads:t.filter(({sampler:e})=>e).map(({buffer:e,sampler:t})=>({sampler:t,buffer:o(e)})),input:n?o(n.buffer):void 0,output:e.output?o(e.output):void 0,leaves:e.format}}),buffers:a}}arrivals(e){return this.note(e,Q.arrivals),this.count()}arrived(){this.setArrivals(e=>e+1)}async fetched(e){let t=u(e),n=this.view.$ahead,r=n?.refused(t);if(r)throw r.told??r;let i=fe(t);if(await i.done,i.failed)throw i.failed.told??i.failed;return le(t,i,n),new Uint8Array(i.bytes)}report(e,t){console.warn(`${this.view.$type.typeName}: ${e}: ${t}`)}loaderStatus(e,t,n){let r=this.objectsBy.get(e);t&&this.view.$ahead?.done(we(()=>r.$named?.())),(r.status!==t||r.errorString!==n)&&queueMicrotask(()=>{r.status=t,r.errorString=n,s()})}request(){this.ask()}lost(e){this.lose(e)}},Ti=3,Ei=6e4,Di=[],Oi=!1,$=null,ki=new Set;function Ai(e){if($||Oi)return $;Oi=!0,setTimeout(()=>Oi=!1);let t=performance.now();return Di=Di.filter(e=>t-e<Ei),Di.push(t),Di.length>Ti&&($=`the GPU was lost: ${e}`),$}var ji=new Set,Mi=null,Ni=e=>{ji.add(e),Mi||(Mi=new MessageChannel,Mi.port1.onmessage=()=>{ji.clear(),Mi.port1.close(),Mi=null},Mi.port2.postMessage(0))};function Pi(e,t,r,i,a){let[o,s]=_e(null,e.$owner),[c,l]=_e(0,e.$owner),[u,d]=_e(0,e.$owner),f=new Set,p=new Map,[m,h]=_e(0,e.$owner),g=new Map,_=Ce(e.$owner??null,()=>Te(e=>({owner:De(),end:e}))),v=!1,y=0,b=!1,x=!1,ee=!1,S=!1,C=!!i&&!a,w=()=>C&&!!E?.isContextLost(),T=t.$view3d={renderer:`wgpu`,backend:null,view:e,frames:0,held:0,get due(){return v},builds:0,lost:0,reads:0,pieces:0,objects:()=>j.objectsBy.size,error:null,probe:null,memory:()=>Jr?.buffer.byteLength??0};e.$view=()=>(ee=!0,!t.$drawn&&!w()&&Z(()=>o()?.again()),S?0:u());let te=Er(),ne=0,E=null,D=null,O=0,re=null,ie=()=>{let e=document.timeline?.currentTime;return re!==null&&e!=null&&re===e},ae=e=>{if(y=0,ne=0,b||X||!v||w())return;if(e===void 0&&ie()){T.held++,y=requestAnimationFrame(ae);return}let n=performance.now(),i=te.wait(n);if(i)return void(ne=setTimeout(ae,i));if(!D){if(v=!1,Z(()=>o()?.frame(),!1)){T.frames++;let e=performance.now();r(n,e),T.probe?.(`draw`,n,e),ee&&(t.$drawn=mi(t),re=document.timeline?.currentTime??null,Ni(T),d(e=>e+1))}D=E?.fenceSync(E.SYNC_GPU_COMMANDS_COMPLETE,0)??null,D?(k=n,oe=performance.now(),se=de,ce()):te.drew(n,performance.now())}},k=0,oe=0,se=!1,A=()=>E.isContextLost()||E.getSyncParameter(D,E.SYNC_STATUS)===E.SIGNALED,ce=()=>{clearTimeout(O),O=0;let e=performance.now();if(!A()){oe=e,se=de,O=setTimeout(ce,4),le&&ge();return}E.deleteSync(D),D=null;let t=Ar(oe,e,se?fe:null);le=jr(oe,e),T.probe?.(`gpu`,k,t),te.drew(k,t),v&&!y&&ae()},le=!1,ue=0,de=!1,fe=1/0,pe=0,me=new MessageChannel;me.port1.onmessage=()=>{de=!1,D&&ce()};let he=new ResizeObserver(()=>{he.unobserve(t),b||(de=!0,fe=1/0,me.port2.postMessage(0),D&&ce())}),ge=()=>{ue||b||(ue=requestAnimationFrame(e=>{ue=0,de&&(fe=e),de=!1,he.observe(t),D&&ce();let n=D||v||T.frames!==pe;pe=T.frames,le&&n&&ge()}))},ve=()=>{if(!(v||X)){if(v=!0,!ji.has(T))return void queueMicrotask(ae);T.held++,y=requestAnimationFrame(ae)}},ye=e=>{i?(b=!0,ki.delete(ke),i(x),d(e=>e+1)):(T.error=e,console.error(`View3D: ${T.error}`))},be=null,xe=null,Se=e=>{let t=xe;if(!(b||X)){if(C)return void queueMicrotask(()=>M(`its GPU was lost: ${e}`));if(!t)return void(be??=e);Oe(t,e)}},Oe=(t,n)=>{be=null,xe=null,s(null),queueMicrotask(()=>Z(()=>t.free()));for(let e of g.values())e();g.clear(),f.clear(),p.clear();let r=Ai(n);if(r)return void ye(r);T.lost++,j=new wi(e,l,c,ve,Se),Le()},j=new wi(e,l,c,ve,Se),ke=()=>{b||(ze(),i(x),d(e=>e+1))};i&&ki.add(ke);let M=e=>{b||(console.warn(`View3D: drawn by the JavaScript renderer, as wgpu could not draw it: ${e}`),ke())},Ae=()=>M(`its WebGL 2 context was lost`);C&&t.addEventListener(`webglcontextlost`,Ae);let je=()=>{C&&queueMicrotask(()=>M(X)),T.error=X,v=!1,y&&cancelAnimationFrame(y),y=0,clearTimeout(ne),ne=0};X?je():Xr.add(je);let Me=e=>{g.get(e)?.();let t=Ce(_.owner,()=>Te(t=>{let n=null;return Ee(()=>{S=!0;try{return j.readAgain(e)}finally{S=!1}},t=>{let r=n;if(n=t,!r)return;let i=p.get(e);for(let[n,a]of t)r.has(n)&&oi(r.get(n),a)||(i||p.set(e,i=new Set),i.add(n));i&&h(e=>e+1)}),t}));g.set(e,t)},Ne=e=>{g.get(e)?.(),g.delete(e)},Pe=(e,t)=>[Math.max(1,Math.round(e*devicePixelRatio)),Math.max(1,Math.round(t*devicePixelRatio))];[t.width,t.height]=we(()=>Pe(e.width,e.height));let Fe=!1,Ie=e=>!i||Fe||b?!1:(M(e),!0),Le=()=>{Qr=Qr.then(async()=>{if(b)return;if(be=null,$)return void ye($);if(a&&!await Rr()){if(b)return;b=!0,ki.delete(ke),a(),d(e=>e+1);return}if(X)return void Ie(X);if($r)throw Error($r);if(Kr||await Yr(),X)return void Ie(X);x=!0;let e=await ti(t,j);if(b)return void Z(()=>e.free());if(X||(T.backend=Z(()=>e.backend(),null),X))return void(Z(()=>e.free()),Ie(X));if(T.backend===`webgl2`&&(E=t.getContext(`webgl2`)),be!==null)return void Oe(e,be);xe=e,Fe=!0,s(()=>e)}).catch(async e=>{if(Zr(e))return void Ie(X);if(!(C&&b)){if(!$&&T.lost&&!await navigator.gpu?.requestAdapter().catch(()=>null)||$){$??=`the GPU was lost, and none is to be had again: ${e?.message??e}`;for(let e of[...ki])e();b||ye($)}else Ie(String(e?.message??e))||(T.error=String(e?.message??e),console.error(`View3D: ${T.error}`))}})};Le(),n(()=>({view:o(),width:e.width,height:e.height}),({view:e,width:t,height:n})=>{e&&!w()&&Z(()=>e.resize(...Pe(t,n)))}),n(()=>{let e=o();if(m(),!e||w())return null;let t=T.probe?performance.now():0;j.reading++,j.crossed=0;for(let e of j.unsteady)f.add(e);j.unsteady.clear();let n=[];for(let[e,t]of p)if(!f.has(e))for(let r of t)n.push(e,Math.floor(r/ii),r%ii);p.clear();let r=Uint32Array.from(f);f.clear();let i=new Map;for(let e of r){let t=j.asked.get(e);t&&i.set(e,t),j.asked.delete(e)}let a;S=!0;try{a=we(()=>Z(()=>e.build(r,Uint32Array.from(n)),null))}finally{S=!1}if(!a)return null;T.builds++,T.reads=j.crossed,T.pieces=Z(()=>e.pieces(),T.pieces);for(let[e,t]of i){let n=j.asked.get(e);n?.size===t.size&&[...n].every(e=>t.has(e))&&j.grown.delete(e)}let s=[...j.grown];return j.grown.clear(),{from:t,left:a,grown:s,marked:r}},e=>{if(e){for(let t of e.left)Ne(t),j.drop(t);for(let t of e.grown)Me(t);for(let t of e.marked)j.asked.has(t)||Ne(t);T.probe?.(`sync`,e.from,performance.now())}});let Re=!1;function ze(){if(Re)return;Re=!0,b=!0,ki.delete(ke),Xr.delete(je),t.removeEventListener(`webglcontextlost`,Ae);for(let e of g.values())e();g.clear(),_.end(),y&&cancelAnimationFrame(y),y=0,clearTimeout(ne),ne=0,clearTimeout(O),O=0,ue&&cancelAnimationFrame(ue),ue=0,he.disconnect(),me.port1.close(),D&&E.deleteSync(D),D=null;let e=xe;xe=null,e&&(s(null),Z(()=>e.free()))}return ze}var Fi=new CSSStyleSheet;Fi.replaceSync(`.qq-view3d { position: absolute; left: 0; top: 0; width: 100%; height: 100%; pointer-events: none; }`),document.adoptedStyleSheets.push(Fi);function Ii(e){return e.$given??=g(e,()=>{if(!e.visible)return null;let t=null,n=null,r=null,i=!1;if(e.$model){let n=e.$shape();n&&(t={node:e,shape:n,world:e.$world(),bones:e.$bones(),weights:e.$weights(),bias:Number(e.depthBias)||0,instances:e.$instances(),materials:e.$materials().map(Li),mirrors:!!e.receivesReflections,mirrored:!!e.castsReflections})}else e.$light?n=e.$light():e.$mirror?r=e.$mirror():e.$camera&&(i=!0);return{node:e,opacity:e.opacity,model:t,light:n,probe:r,camera:i,unread:!!e.$unread?.(),inside:C(e).map(Ii)}}),e.$given()??null}function Li(e){return e?.$material?(e.$drawn??=g(e,()=>e.$material()),e.$drawn()??null):null}function Ri(e){let t=[],n=[],r=[],i=[],a=[],o=[],s=null,c=(e,l)=>{if(!e)return;let{node:u}=e;e.unread&&o.push(u),(u.$model||u.$paint)&&a.push(u);let d=l*e.opacity;e.model?t.push({...e.model,opacity:d}):e.light?n.push(e.light):e.probe?i.push(e.probe):e.camera&&(s??=u);let f=u.$paint?.(d);f&&r.push(f);for(let t of e.inside)c(t,d)},l=C(e.$scene).map(Ii);e.importScene?.$spatial&&l.push(Ii(e.importScene));for(let e of l)c(e,1);if(n.some(e=>e.scope)){let e=new Set(n.map(e=>e.scope)),r=[],i=0,a=o=>{if(!o)return;let s=e.has(o.node);s&&r.push(o.node),o.model&&(t[i++].lights=n.filter(e=>!e.scope||r.includes(e.scope)));for(let e of o.inside)a(e);s&&r.pop()};for(let e of l)a(e)}return{models:t,lights:n,paints:r,probes:i,declared:a,loaders:o,camera:s}}var zi=2;function Bi(e,{models:t,probes:n,declared:r}){let i=e.environment;return i?.fog?.$fog?.()||i?.lightProbe||[].concat(i?.effects??[]).some(e=>e&&!e.$kind)||n.length||t.some(({opacity:e,materials:t})=>t.some(t=>t?.solid&&(e<1||t.opacity<1)))?!0:r.some(e=>e.$paint||e.skin||e.skeleton||e.geometry?.$held?.().attributes.some(({componentType:e})=>e===zi)?!0:e.$materials().some(e=>{if(e?.$custom)return!0;let t=Li(e);return t?[t.map,...Object.values(t.maps??{})].some(e=>e?.data&&e.data.format!==`RGBA8`):!1}))}function Vi(e){let t=new Set,n=new Set;for(let{node:r,shape:i,opacity:a}of Ri(e).models)t.add(i),a>.01&&Hi(r)&&n.add(i);let r=[],i=(e,a)=>{let o=e.$model&&e.pickable?e.$shape():null;o&&t.has(o)&&r.push({node:e,shape:o,exact:n.has(o),placed:e.$world(),instances:e.$instances()});let s=a&&e.visible!==!1;if(s&&e.$picks)for(let t of e.$picks())r.push({...t,exact:!0,instances:null});for(let t of C(e))i(t,s)};for(let t of C(e.$scene))i(t,!0);return e.importScene?.$spatial&&i(e.importScene,!0),r}function Hi(e){for(let t=e;t;t=t.parent)if(t.pickable)return!0;return!1}function Ui(e,t,n){let r=e.$seeing(),{width:i,height:a}=e,o=a-n;if(!r||!(t>=0&&t<i&&o>=0&&o<a))return null;let s=r.$projection(i,a),c=(t/(i/2)-1)/s[0],l=(o/(a/2)-1)/s[5],u=r.$world(),d=!!r.$flat;return{origin:d?A(u,c,l,0):A(u,0,0,0),direction:S(x(ne(u),d?0:c,d?0:l,-1))}}var Wi=e=>[Number(e?.x)||0,Number(e?.y)||0,Number(e?.z)||0];function Gi(e,t){return t?we(()=>tt(Vi(e),t.origin,t.direction)):[]}var Ki=()=>new h(0,0,0);function qi(e){return e?{objectHit:e.node,itemHit:null,distance:Math.sqrt(e.distance),instanceIndex:e.instance,hitType:1,uvPosition:new p(e.uv[0],e.uv[1]),scenePosition:v(e.scene),position:v(e.local),normal:v(e.normal),sceneNormal:v(e.sceneNormal)}:{objectHit:null,itemHit:null,distance:0,instanceIndex:-1,hitType:0,uvPosition:new p(0,0),scenePosition:Ki(),position:Ki(),normal:Ki(),sceneNormal:Ki()}}var Ji=e(`View3D`,_,{properties:{camera:null,environment:null,importScene:null,renderMode:0,renderFormat:0,extensions:void 0,explicitTextureWidth:0,explicitTextureHeight:0},enums:{Offscreen:0,Underlay:1,Overlay:2,Inline:3},methods:{get scene(){return this.$scene},get renderStats(){return this.$stats},get effectiveTextureSize(){return{width:this.width,height:this.height}},mapFrom3DScene(e){let t=this.$seeing(),{width:n,height:r}=this;if(!t||!(n>0)||!(r>0))return Ki();let i=t.$seen(e,n,r);return new h(i.x*n,i.y*r,i.z)},mapTo3DScene(e){let t=this.$seeing(),{width:n,height:r}=this;return!t||!(n>0)||!(r>0)?Ki():t.$place(new h(e.x/n,e.y/r,e.z),n,r)},pick(e,t){return qi(Gi(this,we(()=>Ui(this,Number(e),Number(t))))[0])},pickAll(e,t){return Gi(this,we(()=>Ui(this,Number(e),Number(t)))).map(qi)},rayPick(e,t){return qi(Gi(this,{origin:Wi(e),direction:Wi(t)})[0])},rayPickAll(e,t){return Gi(this,{origin:Wi(e),direction:Wi(t)}).map(qi)},setTouchpoint(){},bakeLightmap(){},rebuildExtensionList(){}},setup(e,t){let r=()=>{let e=document.createElement(`canvas`);return e.className=`qq-view3d`,e.width=e.height=0,e},i=r();e.$node.append(i);let a=()=>{let e=r();i.replaceWith(e),i=e},o=e.$scene=d(null,()=>ae({}));Object.defineProperties(o,{$static:{get:()=>e.$static},$extra:{get:()=>e.$extra},$track:{value:()=>e.$track()}}),`environment`in t||l(e,`environment`).provide(d(null,()=>de({})));let s=null;e.$seeing=()=>e.camera??s;let c=null,u=Qi(e.$stats=d(null,()=>Yi({}))),f=De(),p=!1;f&&Se(()=>p=!0);let m=!0,[h,g]=_e(0,e.$owner);Nr()===`wgpu`?_(Ir()?void 0:()=>Ce(f,y)):y();function _(t,r){e.$canvas={element:i},e.$view=()=>0;let o=Ir()?void 0:e=>Ce(f,()=>{m=!1,r?.gaveUp(),e&&a(),y()}),c=Pi(e,i,(e,t)=>{r?.drew(),u(e,t)},o,t);De()&&Se(c),n(()=>({camera:e.camera??Ri(e).camera,width:e.width,height:e.height}),({camera:e,width:t,height:n})=>{s=e,e&&Object.assign(e,{$width:t,$height:n})})}function v(t,o){let s=i;i=r(),s.before(i);let c=()=>s.remove();Se(c),e.$ahead=o;let l=()=>{o.end(),e.$ahead=null};Se(l);let u=!1;_(void 0,{drew:c,gaveUp(){u=!0,c(),l(),queueMicrotask(()=>{p||t()})}});let d=e.$view;e.$view=e=>(h(),d(e)),n(()=>{let t=Ri(e);return{alone:Bi(e,t),named:t.loaders.map(e=>e.$named())}},({alone:e,named:n})=>{o.keep(n),e&&!u&&queueMicrotask(()=>{p||u||(u=!0,t(),Ce(f,()=>{a(),y()}),g(e=>e+1))})})}function y(){Te(b)}function b(t){let r=!1,a=me(),o=!1,l=i.getContext(`bitmaprenderer`),d=i.$view3d={renderer:`js`,backend:`webgl2`,frames:0,held:0,builds:0,error:null,probe:null,view:e,get due(){return r||c!==null}},h=0,g=0,_=Er(),y=()=>{if(!ji.has(d))return void queueMicrotask(x);d.held++,h=requestAnimationFrame(()=>{h=0,x()})},b=Et(()=>{!c&&T&&(c=T,y())});De()&&Se(()=>{o||a.end(),b(),h&&cancelAnimationFrame(h),clearTimeout(g)});let x=()=>{if(r)return;let e=performance.now(),t=_.wait(e);if(t)return void(g=setTimeout(x,t));let n=c;c=null;let a=Tr(n,i,l,w);T=n,w&&(Ni(d),S(e=>e+1));let o=performance.now();a&&(u(e,o),d.frames++),d.probe?.(`draw`,e,o),_.drew(e,o)},[ee,S]=_e(0,e.$owner),C=!1,w=0,T=null;e.$canvas={element:i},e.$view=e=>{let t=e?2:1;return w&t||(w|=t,!c&&T&&(y(),c=T)),C?0:ee()},n(()=>{let e=d.probe?performance.now():0;C=!0;try{return ne()}finally{C=!1,d.builds++,d.probe?.(`sync`,e,performance.now())}},e=>{r||(s=e.camera,e.camera&&Object.assign(e.camera,{$width:e.width,$height:e.height}),e.turn&&m?(m=!1,r=!0,queueMicrotask(te)):(c||y(),c={...e,camera:e.eye}))});function te(){p||(o=!0,t(),a.hand(),c=null,Ce(f,()=>Te(e=>v(e,a))),S(e=>e+1))}function ne(){let{width:t,height:n}=e,i=Ri(e),{models:o,lights:s,paints:c,probes:l,loaders:u,camera:d}=i,f=e.camera??d,p=!1;if(!r){a.sighting();let t=m&&u.length>0&&!Bi(e,i)&&Br()?u.map(e=>e.$ready(a)):[];a.sighted(),t.includes(null)||(p=t.includes(!0),p||a.spend())}return{width:t,height:n,camera:f,turn:p,models:o,lights:s,paints:c,probes:l,eye:f?.$world()??null,projection:f?.$projection(t,n)??null,far:f?.clipFar??0,near:f?.clipNear??0,environment:(e.environment??de).$environment?.()??$i}}}}}),Yi=e(`RenderStats`,i,{properties:{fps:0,frameTime:0,renderTime:0,renderPrepareTime:0,syncTime:0,maxFrameTime:0,extendedDataCollectionEnabled:!1,drawCallCount:0,drawVertexCount:0,imageDataSize:0,meshDataSize:0,renderPassCount:0,renderPassDetails:``,textureDetails:``,meshDetails:``,pipelineCount:0,materialGenerationTime:0,effectGenerationTime:0,pipelineCreationTime:0,vmemAllocCount:0,vmemUsedBytes:0,graphicsApiName:`OpenGL`,lastCompletedGpuTime:0},methods:{releaseCachedResources(){}}}),Xi=200,Zi=1e3;function Qi(e){let n=performance.now(),r=0,i=0,a=0,o=Xi,s=!0;return(c,u)=>{let d=u-n;n=u,o+=d;let f={};o>=Xi&&(o-=Xi,Object.assign(f,{frameTime:d,renderTime:u-c})),s?s=!1:(r++,i=Math.max(i,d),a+=d),a>=Zi&&(a-=Zi,Object.assign(f,{fps:r,maxFrameTime:i}),r=i=0);let p=!1;for(let t in f)l(e,t).write(f[t])&&(p=!0);p&&t()}}var $i={clear:[0,0,0,0],probe:null,sky:!1,blur:0,samples:0,tonemap:1,depth:!0};export{Ie as a,Re as i,Ur as n,Fe as o,Ue as r,je as s,Ji as t};