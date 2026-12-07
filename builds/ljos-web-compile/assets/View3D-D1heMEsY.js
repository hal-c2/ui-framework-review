const __vite__mapDeps=(i,m=__vite__mapDeps,d=(m.f||(m.f=["./drawn-LnoKFGc7.js","./object-CEhtTGMD.js","./solid-CRoHUv34.js","./guard-EAeKdWEO.js","./CustomMaterial-TVThq3SV.js","./effects-B0DOvJoY.js","./values-bxriiyF4.js","./mesh-CbcISGlR.js","./states-BHqL9lUf.js","./Animation-DdXfDsGg.js","./jobs-DfOqyOpw.js","./scene-DasJWbRT.js","./preload-helper-DclECHGd.js","./paint-C01jtPER.js"])))=>i.map(i=>d[i]);
import{C as e,G as t,H as n,Jt as r,Pt as i,U as a,V as o,en as s,it as c,kt as l,qt as u,ut as d}from"./object-CEhtTGMD.js";import{c as f,o as p,r as m,s as h}from"./values-bxriiyF4.js";import{t as g}from"./compute-CDee7An1.js";import{t as _}from"./Item-Chl1Zq2s.js";import{A as v,D as y,E as b,O as ee,S as te,_ as x,a as S,b as C,f as w,g as T,h as ne,i as E,k as D,m as O,o as re,p as ie,r as ae,s as k,t as oe,u as se,x as A,y as ce}from"./mesh-CbcISGlR.js";import{C as le,b as ue,h as de,v as fe,w as pe,x as me,y as he}from"./scene-DasJWbRT.js";import{a as ge,b as _e}from"./guard-EAeKdWEO.js";import{d as ve,f as ye,p as be,u as xe}from"./effects-B0DOvJoY.js";import{t as Se}from"./paper-Dr0eOu6s.js";import{Dt as j,Jt as Ce,Zt as we,j as Te,k as Ee,sn as De}from"./solid-CRoHUv34.js";import{n as Oe}from"./wasm-check-D1hVEddL.js";import{t as ke}from"./preload-helper-DclECHGd.js";import{t as M}from"./CustomMaterial-TVThq3SV.js";var N=new Float32Array,Ae=[0,0,0];function je(e,t,n,r,i,a,o){let s=C(n,r,Ae,i);e.set([s[0],s[4],s[8],s[12],s[1],s[5],s[9],s[13],s[2],s[6],s[10],s[14],...ue(a),...o],t*20)}var Me=e=>[Number(e?.x)||0,Number(e?.y)||0,Number(e?.z)||0],Ne=e=>[...Me(e),Number(e?.w)||0];function Pe(e,t){return[0,1,2].map(n=>[e[t+n],e[t+4+n],e[t+8+n]])}var Fe=o(`Instancing`,E,{properties:{instanceCountOverride:-1,hasTransparency:!1,depthSortingEnabled:!1,shadowBoundsMinimum:new h(1,1,1),shadowBoundsMaximum:new h(-1,-1,-1)},signals:[`instanceTableChanged`,`instanceNodeDirty`],methods:{instancePosition(e){let t=this.$entry(e);if(t<0)return new h(0,0,0);let n=this.$data();return new h(n[t+3],n[t+7],n[t+11])},instanceScale(e){let t=this.$entry(e);return t<0?new h(0,0,0):v(Pe(this.$data(),t).map(([e,t,n])=>Math.hypot(e,t,n)))},instanceRotation(e){let t=this.$entry(e);if(t<0)return new m(1,0,0,0);let[n,r,i]=Pe(this.$data(),t).map(x);return te(y([...n,0,...r,0,...i,0,0,0,0,1]))},instanceColor(e){let t=this.$entry(e);if(t<0)return u(``);let n=this.$data();return s(n[t+12],n[t+13],n[t+14],n[t+15])},instanceCustomData(e){let t=this.$entry(e);if(t<0)return new f(0,0,0,0);let n=this.$data();return new f(n[t+16],n[t+17],n[t+18],n[t+19])},$entry(e){let t=Math.trunc(Number(e))*20;return t>=0&&t<this.$data().length?t:-1}},setup(e){let t=N;e.$data=re(e,()=>{let n=e.$made?.()??N;return(n.length!==t.length||n.some((e,n)=>e!==t[n]))&&(t=n),t}),e.$count=()=>{let t=e.$data().length/20,n=e.instanceCountOverride;return n>=0?Math.min(n,t):t},e.$table=()=>({data:e.$data(),count:e.$count(),sheer:!!e.hasTransparency,sorted:!!e.depthSortingEnabled}),a(()=>e.$data(),()=>void e.instanceTableChanged())}}),Ie=o(`InstanceListEntry`,E,{properties:{position:new h(0,0,0),scale:new h(1,1,1),eulerRotation:new h(0,0,0),rotation:new m(1,0,0,0),color:`#ffffff`,customData:new f(0,0,0,0)},resolve:{color:r},setup(e,t){e.$instance=!0;let[n,r]=_e(!(`rotation`in t)||`eulerRotation`in t,e.$owner);e.$angled=r,e.$turn=()=>{if(n())return se(...Me(e.eulerRotation));let{scalar:t,x:r,y:i,z:a}=e.rotation;return[t,r,i,a]}}});for(let[e,t]of[[`eulerRotation`,!0],[`rotation`,!1]]){let{get:n,set:r}=Object.getOwnPropertyDescriptor(Ie.proto,e);Object.defineProperty(Ie.proto,e,{get:n,set(e){this.$angled(t),r.call(this,e)},enumerable:!0,configurable:!0})}var Le=e=>e==null?[]:Array.isArray(e)?e:[e],Re=o(`InstanceList`,Fe,{properties:{instances:void 0,instanceCount:n(e=>e.$instances().length)},setup(e){e.$instances=()=>{e.$track();let t=[...e.$static??[],...e.$extra??[]];return[...t,...Le(e.instances).filter(e=>!t.includes(e))].filter(e=>e?.$instance)},e.$made=()=>{let t=e.$instances(),n=new Float32Array(t.length*20);return t.forEach((e,t)=>{je(n,t,Me(e.position),Me(e.scale),e.$turn(),e.color,Ne(e.customData))}),n}}});function ze(e){let t=new DataView(e);if(e.byteLength<20||t.getUint32(0,!0)!==1380545617)return{error:`is not a table of instances`};if(t.getUint16(4,!0)>1)return{error:`is of version ${t.getUint16(4,!0)}, which is too new`};let n=t.getUint32(8,!0),r=t.getUint32(12,!0),i=t.getUint32(16,!0);return n!==80||e.byteLength!==20+i*n?{error:`is not as long as it says`}:new Float32Array(e.slice(r,r+i*n))}var Be=new TextDecoder;function Ve(e){let t=new DOMParser().parseFromString(Be.decode(e),`application/xml`).documentElement;if(t?.localName!==`InstanceTable`)return{error:`has no InstanceTable`};let n=[...t.children].filter(e=>e.localName===`Instance`),r=new Float32Array(n.length*20);return n.forEach((e,t)=>{let n=(t,n,r)=>{let i=e.getAttribute(t);if(i===null)return r;let a=i.trim().split(/\s+/).map(Number);return Array.from({length:n},(e,t)=>a[t]||0)},i=n(`quaternion`,4,null),a=i?[i[3],i[0],i[1],i[2]]:se(...n(`eulerRotation`,3,Ae));je(r,t,n(`position`,3,Ae),n(`scale`,3,[1,1,1]),a,e.getAttribute(`color`)??`#ffffff`,n(`custom`,4,[0,0,0,0]))}),r}var He=new Set,Ue=o(`FileInstancing`,Fe,{properties:{source:``,instanceCount:n(e=>e.$data().length/20)},setup(e){e.$made=()=>{let t=String(e.source??``);if(!t)return N;let n=d(t),r=he(n,`instances`,/\.bin$/.test(new URL(n,location.href).pathname)?ze:Ve).state();return r?.error?(He.has(n)||console.warn(`FileInstancing: ${n}: ${r.error}`),He.add(n),N):r??N}}}),We=2**-23,Ge=2**-126,Ke=34028234663852886e22,qe=new WeakMap;function Je(e){let t=qe.get(e);return t||qe.set(e,t={at:oe(e,`attr_pos`,3),uv:oe(e,`attr_uv0`,2)??oe(e,`attr_uv1`,2)}),t}function Ye(e,t,n,r,i){let a=Ge,o=Ke;for(let s=0;s<3;s++){if(n[s]===0){if(e[s]<r[s]||e[s]>i[s])return null;continue}let[c,l]=t[s]<0?[i[s],r[s]]:[r[s],i[s]];a=Math.max((c-e[s])*n[s],a),o=Math.min((l-e[s])*n[s],o)}return o>=Math.max(a,0)?a:null}var Xe=(e,t)=>[e[1]*t[2]-e[2]*t[1],e[2]*t[0]-e[0]*t[2],e[0]*t[1]-e[1]*t[0]],Ze=(e,t)=>e[0]*t[0]+e[1]*t[1]+e[2]*t[2];function Qe(e,{count:t,offset:n},r,i){let{at:a,uv:o}=Je(e),{indices:s}=e,c=e=>{let t=(s?s[e]:e)*3;return[a[t],a[t+1],a[t+2]]},l=null;for(let e=n;e+2<n+t;e+=3){let t=c(e),n=c(e+1),a=c(e+2),o=[n[0]-t[0],n[1]-t[1],n[2]-t[2]],s=[a[0]-t[0],a[1]-t[1],a[2]-t[2]],u=Xe(i,s),d=Ze(o,u);if(!(d>We))continue;let f=[r[0]-t[0],r[1]-t[1],r[2]-t[2]],p=Ze(f,u);if(p<0||p>d)continue;let m=Xe(f,o),h=Ze(i,m);if(h<0||p+h>d)continue;let g=Ze(s,m)/d;!(g>We)||l&&g>=l.along||(l={along:g,index:e,u:p/d,v:h/d,a:t,b:n,c:a,one:o,other:s})}if(!l)return null;let{u,v:d,a:f,b:p,c:m}=l,h=1-u-d,g=e=>{let t=(s?s[e]:e)*2;return o?[o[t],o[t+1]]:[0,0]},[_,v,y]=[g(l.index),g(l.index+1),g(l.index+2)];return{local:[0,1,2].map(e=>h*f[e]+u*p[e]+d*m[e]),uv:[h*_[0]+u*v[0]+d*y[0],h*_[1]+u*v[1]+d*y[1]],normal:x(Xe(l.one,l.other))}}function $e(e,t,n,r){let i=Ye(t,n,r,e.min,e.max);if(i===null)return null;let a=[0,1,2].map(e=>t[e]+n[e]*i),{min:o,max:s}=e;return{local:a,uv:[(a[0]-o[0])/(s[0]-o[0]),(a[1]-o[1])/(s[1]-o[1])],normal:[0,0,0]}}function et(e,t,n,r,i){let a=w(n)??k,o=A(a,...r),s=x(b(a,...i,0).slice(0,3)),c=s.map(e=>Math.abs(e)<=1e-5?0:1/e),l=e.subsets.reduce((e,{min:t,max:n})=>({min:e.min.map((e,n)=>Math.min(e,t[n])),max:e.max.map((e,t)=>Math.max(e,n[t]))}));if(l.min.some((e,t)=>e>l.max[t])||Ye(o,s,c,l.min,l.max)===null)return null;let u=ne(n),d=null;for(let i of e.subsets){let a=t?Ye(o,s,c,i.min,i.max)!==null&&Qe(e,i,o,s):$e(i,o,s,c);if(!a)continue;let l=A(n,...a.local),f=Math.fround((r[0]-l[0])**2+(r[1]-l[1])**2+(r[2]-l[2])**2);(!d||f<d.distance)&&(d={...a,scene:l,distance:f,sceneNormal:ee(u,...a.normal)})}return d}function tt(e,t,n){let r=[];for(let i=e.length-1;i>=0;i--){let{node:a,shape:o,exact:s,placed:c,instances:l}=e[i];if(!o.subsets.length)continue;let u=s&&o.drawMode===7,d=l?l.count:1;for(let e=0;e<d;e++){let i=et(o,u,l?nt(l,e):c,t,n);i&&r.push({...i,node:a,instance:e})}}return r.sort((e,t)=>e.distance-t.distance)}function nt({data:e,local:t,above:n},r){let i=r*20,a=[e[i],e[i+4],e[i+8],0,e[i+1],e[i+5],e[i+9],0,e[i+2],e[i+6],e[i+10],0,e[i+3],e[i+7],e[i+11],1];return O(n,O(a,t))}var rt=15,it=[0,0,0,0],at=`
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
`,P,F,I,L,bt=!1;function xt(e,t){return e==null||e.given===t?!1:(e.given=t,!0)}function St(e,t){if(e==null)return!1;let n=e.given;if(n?.length===t.length){let e=Array.isArray(t)?Ct(n,t):wt(n,t);if(e===t.length)return!1;for(let r=e;r<t.length;r++)n[r]=t[r];return!0}return e.given=Float64Array.from(t),!0}function Ct(e,t){let n=0;for(;n<t.length&&e[n]===t[n];)n++;return n}function wt(e,t){let n=0;for(;n<t.length&&e[n]===t[n];)n++;return n}var R={f:(e,t)=>xt(e,t)&&F.uniform1f(e,t),i:(e,t)=>xt(e,t)&&F.uniform1i(e,t),fv:(e,t)=>St(e,t)&&F.uniform1fv(e,t),f2:(e,t)=>St(e,t)&&F.uniform2fv(e,t),f3:(e,t)=>St(e,t)&&F.uniform3fv(e,t),f4:(e,t)=>St(e,t)&&F.uniform4fv(e,t),i2:(e,t)=>St(e,t)&&F.uniform2iv(e,t),i4:(e,t)=>St(e,t)&&F.uniform4iv(e,t),m3:(e,t)=>St(e,t)&&F.uniformMatrix3fv(e,!1,t),m4:(e,t)=>St(e,t)&&F.uniformMatrix4fv(e,!1,t)};function z(e,t,n){let r=F.createProgram();for(let[n,i]of[[F.VERTEX_SHADER,e],[F.FRAGMENT_SHADER,t]]){let e=F.createShader(n);F.shaderSource(e,i),F.compileShader(e),F.getShaderParameter(e,F.COMPILE_STATUS)||console.warn(`View3D: ${F.getShaderInfoLog(e)}`),F.attachShader(r,e),F.deleteShader(e)}return F.linkProgram(r),F.getProgramParameter(r,F.LINK_STATUS)?{program:r,at:Object.fromEntries(n.map(e=>[e,F.getUniformLocation(r,e)]))}:(console.warn(`View3D: ${F.getProgramInfoLog(r)}`),null)}var Tt=new Set;function Et(e){return Tt.add(e),()=>Tt.delete(e)}function Dt(){P=F=I=L=void 0,bt=!1,Rt=$t=V=H=on=sn=wr=void 0,Yt=U=W=G=vn=bn=Tn=null,K=q=Kn=qn=Jn=lr=mr=null,Vt=new WeakMap,Gt=new WeakMap,Jt=new WeakMap,un=new WeakMap,wn=new WeakMap,Hn=new WeakMap,ir=new WeakMap,sr=new WeakMap,Cr=new WeakMap,Bn=new Map,dr=new Map}function Ot(){if(F!==void 0||(P=new OffscreenCanvas(1,1),F=P.getContext(`webgl2`,{antialias:!1,depth:!0})??null,!F))return F;if(P.addEventListener(`webglcontextlost`,e=>e.preventDefault()),P.addEventListener(`webglcontextrestored`,()=>{Dt();for(let e of[...Tt])e()}),L=z(ot,st,ct),!L)return F=null;bt=!!F.getExtension(`EXT_color_buffer_float`),F.useProgram(L.program),I=L.at,R.i(I.u_map,0),R.i(I.u_bones,1),R.i(I.u_morphed,It),R.i(I.u_probe,Ft),R.i(I.u_mirror,Lt),Nt.forEach((e,t)=>e&&R.i(I[e],Pt[t])),Rt=F.createTexture(),F.activeTexture(F.TEXTURE0+Ft),F.bindTexture(F.TEXTURE_CUBE_MAP,Rt);for(let e=0;e<6;e++)F.texImage2D(F.TEXTURE_CUBE_MAP_POSITIVE_X+e,0,F.RGBA,1,1,0,F.RGBA,F.UNSIGNED_BYTE,new Uint8Array(4));return F.texParameteri(F.TEXTURE_CUBE_MAP,F.TEXTURE_MIN_FILTER,F.NEAREST),F.texParameteri(F.TEXTURE_CUBE_MAP,F.TEXTURE_MAG_FILTER,F.NEAREST),F.activeTexture(F.TEXTURE0+Lt),F.bindTexture(F.TEXTURE_CUBE_MAP,Rt),F.activeTexture(F.TEXTURE0),F.pixelStorei(F.UNPACK_FLIP_Y_WEBGL,!0),F.vertexAttrib3f(1,0,0,1),F.vertexAttrib2f(2,0,0),F.vertexAttrib4f(3,1,1,1,1),F.vertexAttrib4f(4,0,0,0,0),F.vertexAttrib4f(5,0,0,0,0),F.vertexAttrib2f(6,0,0),F.vertexAttrib3f(7,1,0,0),F.vertexAttrib3f(8,0,1,0),F.vertexAttrib4f(13,0,0,0,0),F}var kt={1:5121,2:5120,3:5123,4:5122,5:5125,6:5124,9:5131,10:5126},At={1:0,2:3,3:2,4:1,5:5,6:6,7:4},jt=[`attr_pos`,`attr_norm`,`attr_uv0`,`attr_color`,`attr_joints`,`attr_weights`,`attr_uv1`,`attr_textan`,`attr_binormal`],Mt=[`map`,`normal`,`roughness`,`metalness`,`occlusion`,`emissive`,`opacity`,`bump`,`coat`,`coatRoughness`,`coatNormal`],Nt=[null,`u_normalMap`,`u_roughnessMap`,`u_metalnessMap`,`u_occlusionMap`,`u_emissiveMap`,`u_opacityMap`,`u_normalMap`,`u_coatMap`,`u_coatRoughnessMap`,`u_coatNormalMap`],Pt=[0,2,3,4,5,6,7,2,8,9,10],Ft=11,B=12,It=12,Lt=16,Rt,zt=8;function Bt(e){if(!e)return null;let{count:t,width:n,names:r,data:i}=e,a=F.createTexture();F.activeTexture(F.TEXTURE0+It),F.bindTexture(F.TEXTURE_2D_ARRAY,a),F.pixelStorei(F.UNPACK_FLIP_Y_WEBGL,!1),F.texImage3D(F.TEXTURE_2D_ARRAY,0,F.RGBA32F,n,n,r.length*t,0,F.RGBA,F.FLOAT,i),F.pixelStorei(F.UNPACK_FLIP_Y_WEBGL,!0),F.texParameteri(F.TEXTURE_2D_ARRAY,F.TEXTURE_MIN_FILTER,F.NEAREST),F.texParameteri(F.TEXTURE_2D_ARRAY,F.TEXTURE_MAG_FILTER,F.NEAREST),F.bindTexture(F.TEXTURE_2D_ARRAY,null),F.activeTexture(F.TEXTURE0);let o=e=>r.includes(e)?r.indexOf(e)*t:-1;return{texture:a,count:Math.min(zt,t),at:[o(`attr_pos`),o(`attr_norm`),o(`attr_textan`),o(`attr_binormal`)]}}var Vt=new WeakMap;function Ht(e){let t=Vt.get(e);if(t)return t;let n=F.createVertexArray();F.bindVertexArray(n),F.bindBuffer(F.ARRAY_BUFFER,F.createBuffer()),F.bufferData(F.ARRAY_BUFFER,e.vertices,F.STATIC_DRAW),jt.forEach((t,n)=>{let r=e.entries[t];r&&kt[r.type]&&(F.enableVertexAttribArray(n),F.vertexAttribPointer(n,Math.min(4,r.count),kt[r.type],r.type<9&&t!==`attr_joints`,e.stride,r.offset))});let r=0,i=0;e.indices&&(F.bindBuffer(F.ELEMENT_ARRAY_BUFFER,F.createBuffer()),F.bufferData(F.ELEMENT_ARRAY_BUFFER,e.indices,F.STATIC_DRAW),i=e.indices.BYTES_PER_ELEMENT,r=i===4?F.UNSIGNED_INT:i===2?F.UNSIGNED_SHORT:F.UNSIGNED_BYTE),F.bindVertexArray(null);let a=!!(e.entries.attr_joints&&e.entries.attr_weights),o=!!(e.entries.attr_textan&&e.entries.attr_binormal);return Vt.set(e,t={array:n,kind:r,size:i,mode:At[e.drawMode]??F.TRIANGLES,colors:!!e.entries.attr_color,jointed:a,framed:o,morphs:Bt(e.targets)}),t}var Ut={1:33071,2:33648,3:10497},Wt=()=>({RGBA8:[F.RGBA8,F.RGBA,F.UNSIGNED_BYTE],RGBA16F:[F.RGBA16F,F.RGBA,F.HALF_FLOAT],RGBA32F:[F.RGBA16F,F.RGBA,F.FLOAT],R8:[F.R8,F.RED,F.UNSIGNED_BYTE],R16F:[F.R16F,F.RED,F.HALF_FLOAT],R32F:[F.R16F,F.RED,F.FLOAT]}),Gt=new WeakMap,Kt=0;function qt(e,t=0){let n=e.element??e.data,r=e.view?Xt(e):Gt.get(n),i=!r;if(i&&Gt.set(n,r={texture:F.createTexture(),mipped:!1,turn:0,smaller:void 0,larger:void 0,across:void 0,down:void 0}),F.activeTexture(F.TEXTURE0+t),F.bindTexture(F.TEXTURE_2D,r.texture),!e.view){if(i&&e.data){let{pixels:t,width:n,height:r,format:i}=e.data,[a,o,s]=Wt()[i];F.pixelStorei(F.UNPACK_FLIP_Y_WEBGL,!1),F.pixelStorei(F.UNPACK_ALIGNMENT,1),F.texImage2D(F.TEXTURE_2D,0,a,n,r,0,o,s,t),F.pixelStorei(F.UNPACK_ALIGNMENT,4),F.pixelStorei(F.UNPACK_FLIP_Y_WEBGL,!0)}else!e.data&&(i||e.live&&r.turn!==Kt)&&(F.texImage2D(F.TEXTURE_2D,0,F.RGBA,F.RGBA,F.UNSIGNED_BYTE,e.element),r.mipped=!1,r.turn=Kt)}e.mip&&!r.mipped&&(F.generateMipmap(F.TEXTURE_2D),r.mipped=!0);let a=e.min===1,o=e.mip===0?a?F.NEAREST:F.LINEAR:e.mip===1?a?F.NEAREST_MIPMAP_NEAREST:F.LINEAR_MIPMAP_NEAREST:a?F.NEAREST_MIPMAP_LINEAR:F.LINEAR_MIPMAP_LINEAR,s=e.mag===1?F.NEAREST:F.LINEAR,c=Ut[e.horizontal]??F.REPEAT,l=Ut[e.vertical]??F.REPEAT;(e.view||r.smaller!==o||r.larger!==s||r.across!==c||r.down!==l)&&(F.texParameteri(F.TEXTURE_2D,F.TEXTURE_MIN_FILTER,o),F.texParameteri(F.TEXTURE_2D,F.TEXTURE_MAG_FILTER,s),F.texParameteri(F.TEXTURE_2D,F.TEXTURE_WRAP_S,c),F.texParameteri(F.TEXTURE_2D,F.TEXTURE_WRAP_T,l),e.view||Object.assign(r,{smaller:o,larger:s,across:c,down:l})),t&&F.activeTexture(F.TEXTURE0)}var Jt=new WeakMap,Yt=null;function Xt(e){let t=Jt.get(e.element);return t&&(e.down?t.down:t.up)||(Yt||(Yt={texture:F.createTexture(),mipped:!1},F.activeTexture(F.TEXTURE0+B),F.bindTexture(F.TEXTURE_2D,Yt.texture),F.texImage2D(F.TEXTURE_2D,0,F.RGBA,1,1,0,F.RGBA,F.UNSIGNED_BYTE,new Uint8Array(4))),Yt)}function Zt(e,t,n,r){let i=Jt.get(e);i||Jt.set(e,i={width:0,height:0,up:null,down:null});let a=i.width!==t||i.height!==n;Object.assign(i,{width:t,height:n}),F.activeTexture(F.TEXTURE0+B),F.bindFramebuffer(F.READ_FRAMEBUFFER,null);for(let[e,o]of[[1,`up`],[2,`down`]]){if(!(r&e))continue;let s=i[o],c=!s;c&&(s=i[o]={texture:F.createTexture(),frame:F.createFramebuffer(),mipped:!1}),F.bindTexture(F.TEXTURE_2D,s.texture),(c||a)&&F.texImage2D(F.TEXTURE_2D,0,F.RGBA8,t,n,0,F.RGBA,F.UNSIGNED_BYTE,null),F.bindFramebuffer(F.DRAW_FRAMEBUFFER,s.frame),c&&F.framebufferTexture2D(F.DRAW_FRAMEBUFFER,F.COLOR_ATTACHMENT0,F.TEXTURE_2D,s.texture,0),e===1?F.blitFramebuffer(0,0,t,n,0,0,t,n,F.COLOR_BUFFER_BIT,F.NEAREST):F.blitFramebuffer(0,0,t,n,0,n,t,0,F.COLOR_BUFFER_BIT,F.NEAREST),s.mipped=!1}F.bindFramebuffer(F.FRAMEBUFFER,null)}function Qt(e,t,n=bt?F.RGBA16F:F.RGBA8){let r=F.createTexture();return F.activeTexture(F.TEXTURE0+B),F.bindTexture(F.TEXTURE_CUBE_MAP,r),F.texStorage2D(F.TEXTURE_CUBE_MAP,t,n,e,e),F.texParameteri(F.TEXTURE_CUBE_MAP,F.TEXTURE_MIN_FILTER,F.LINEAR_MIPMAP_LINEAR),F.texParameteri(F.TEXTURE_CUBE_MAP,F.TEXTURE_MAG_FILTER,F.LINEAR),F.texParameteri(F.TEXTURE_CUBE_MAP,F.TEXTURE_WRAP_S,F.CLAMP_TO_EDGE),F.texParameteri(F.TEXTURE_CUBE_MAP,F.TEXTURE_WRAP_T,F.CLAMP_TO_EDGE),r}var $t,V,H,en=[`u_from`,`u_ways`,`u_roughness`,`u_resolution`,`u_round`,`u_side`];function tn(){F.bindVertexArray(null),F.disable(F.DEPTH_TEST),F.disable(F.BLEND),F.disable(F.CULL_FACE),F.depthMask(!1)}function nn(e,t,n,r){F.viewport(0,0,n,n);for(let n=0;n<6;n++)F.framebufferTexture2D(F.FRAMEBUFFER,F.COLOR_ATTACHMENT0,F.TEXTURE_CUBE_MAP_POSITIVE_X+n,e,t),R.i(r.u_side,n),F.drawArrays(F.TRIANGLES,0,3)}function rn(e,t,n,r){F.activeTexture(F.TEXTURE0+B),F.bindTexture(F.TEXTURE_CUBE_MAP,e),F.useProgram(V.program),R.i(V.at.u_from,B),R.i(V.at.u_ways,ft),R.f(V.at.u_resolution,n);for(let e=0;e<r;e++)R.f(V.at.u_roughness,e/(r-2)),R.i(V.at.u_round,+(e===r-1)),nn(t,e,n>>e,V.at)}function an(e,t){let n=e**4,r=4*Math.PI/(6*t*t),i=[];for(let t=0;t<128&&i.length<64;t++){let a=0;for(let e=t,n=.5;e;e>>=1,n/=2)e&1&&(a+=n);let o=2*Math.PI*t/mt,s=Math.sqrt((1-a)/(1+(n-1)*a)),c=Math.sqrt(1-s*s),l=2*s*s-1;if(l<=1e-6)continue;let u=1/(mt*(n/(Math.PI*(s*s*(n-1)+1)**2)/4+1e-4)+1e-4);i.push(2*s*c*Math.cos(o),2*s*c*Math.sin(o),l,e===0?0:.5*Math.log2(u/r))}return i}var on,sn;function cn(e,t,n,r){F.activeTexture(F.TEXTURE0+B),F.bindTexture(F.TEXTURE_CUBE_MAP,e),F.useProgram(on.program),R.i(on.at.u_from,B);for(let e=0;e<r-1;e++){let i=an(e/(r-2),n);R.f4(on.at[`u_few[0]`],i),R.i(on.at.u_count,i.length/4),nn(t,e,n>>e,on.at)}F.useProgram(V.program),R.i(V.at.u_from,B),R.i(V.at.u_ways,n/4),R.f(V.at.u_resolution,n),R.f(V.at.u_roughness,0),R.i(V.at.u_round,1),sn||(sn=F.createSampler(),F.samplerParameteri(sn,F.TEXTURE_MIN_FILTER,F.LINEAR),F.samplerParameteri(sn,F.TEXTURE_MAG_FILTER,F.LINEAR),F.samplerParameteri(sn,F.TEXTURE_WRAP_S,F.CLAMP_TO_EDGE),F.samplerParameteri(sn,F.TEXTURE_WRAP_T,F.CLAMP_TO_EDGE)),F.bindSampler(B,sn),nn(t,r-1,n>>r-1,V.at),F.bindSampler(B,null)}function ln(e){let{width:t,levels:n}=e;if(!n||t>F.getParameter(F.MAX_CUBE_MAP_TEXTURE_SIZE))return null;let r=Qt(t,n.length,F.RGBA16F);return F.pixelStorei(F.UNPACK_FLIP_Y_WEBGL,!1),n.forEach((e,n)=>{let r=Math.max(1,t>>n);e.forEach((e,t)=>F.texSubImage2D(F.TEXTURE_CUBE_MAP_POSITIVE_X+t,n,0,0,r,r,F.RGBA,F.HALF_FLOAT,e))}),F.pixelStorei(F.UNPACK_FLIP_Y_WEBGL,!0),F.activeTexture(F.TEXTURE0),e.spent(),{cube:r,levels:n.length}}var un=new WeakMap,dn=6;function fn(e){let t=e.element??e.data,n=un.get(t);if(n!==void 0)return n;if(e.data?.baked&&e.data.sides===6)return!e.data.levels&&e.data.reread?(e.data.reread(),null):(un.set(t,n=ln(e.data)),n);if($t??=z(lt,dt,[`u_from`,`u_screen`,`u_side`]),V??=z(lt,pt,en),!$t||!V)return un.set(t,null),null;let r=e.data?.height??e.element.naturalHeight??e.element.height,i=Math.max(512,Math.floor(r*.5)),a=Math.min(Math.floor(Math.log2(i))+1,dn);tn();let o=F.createFramebuffer();F.bindFramebuffer(F.FRAMEBUFFER,o);let s=Qt(i,Math.floor(Math.log2(i))+1);qt(e,B);let c=Gt.get(t);c&&(c.smaller=void 0),F.activeTexture(F.TEXTURE0+B),F.texParameteri(F.TEXTURE_2D,F.TEXTURE_MIN_FILTER,F.LINEAR),F.texParameteri(F.TEXTURE_2D,F.TEXTURE_MAG_FILTER,F.LINEAR),F.texParameteri(F.TEXTURE_2D,F.TEXTURE_WRAP_S,F.CLAMP_TO_EDGE),F.texParameteri(F.TEXTURE_2D,F.TEXTURE_WRAP_T,F.CLAMP_TO_EDGE),F.useProgram($t.program),R.i($t.at.u_from,B),R.i($t.at.u_screen,+!e.data?.linear),nn(s,0,i,$t.at),F.generateMipmap(F.TEXTURE_CUBE_MAP);let l=Qt(i,a);return rn(s,l,i,a),F.bindFramebuffer(F.FRAMEBUFFER,null),F.deleteFramebuffer(o),F.deleteTexture(s),F.activeTexture(F.TEXTURE0),F.useProgram(L.program),un.set(t,n={cube:l,levels:a}),n}function pn(e,t,n,r,i){H??=z(gt,_t,[`u_back`,`u_eye`,`u_turn`,`u_from`,`u_level`,`u_exposure`,`u_tonemap`]);let a=H&&w(n);a&&(tn(),F.useProgram(H.program),R.i(H.at.u_from,Ft),R.m4(H.at.u_back,a),R.m3(H.at.u_eye,[r[0],r[1],r[2],r[4],r[5],r[6],r[8],r[9],r[10]]),R.m3(H.at.u_turn,t.probe.turn),R.f(H.at.u_level,t.blur*(e.levels-2)),R.f(H.at.u_exposure,t.probe.exposure),R.i(H.at.u_tonemap,i),F.drawArrays(F.TRIANGLES,0,3),F.useProgram(L.program))}function mn([e,t,n],r){let i=e=>.585122381*Math.sqrt(e)+.783140355*e**.25-.368262736*e**.125,a=e=>(e*(.15*e+.05)+.004)/(e*(.15*e+.5)+.06)-.02/.3,o=e=>r===1?i(e):r===2?i(Math.min(1,Math.max(0,e*(2.51*e+.03)/(e*(2.43*e+.59)+.14)))):r===3?(e=Math.max(0,e-.004),e*(6.2*e+.5)/(e*(6.2*e+1.7)+.06)):r===4?i(a(e*2)/a(11.2)):e;return[o(e),o(t),o(n)]}var U=null;function hn(e,t,n,r){return n=Math.min(n,F.getParameter(F.MAX_SAMPLES)),n<2?null:(U??={frame:F.createFramebuffer(),color:F.createRenderbuffer(),depth:F.createRenderbuffer()},(U.width!==e||U.height!==t||U.samples!==n||U.format!==r)&&(Object.assign(U,{width:e,height:t,samples:n,format:r}),F.bindRenderbuffer(F.RENDERBUFFER,U.color),F.renderbufferStorageMultisample(F.RENDERBUFFER,n,r,e,t),F.bindRenderbuffer(F.RENDERBUFFER,U.depth),F.renderbufferStorageMultisample(F.RENDERBUFFER,n,F.DEPTH_COMPONENT24,e,t),F.bindFramebuffer(F.FRAMEBUFFER,U.frame),F.framebufferRenderbuffer(F.FRAMEBUFFER,F.COLOR_ATTACHMENT0,F.RENDERBUFFER,U.color),F.framebufferRenderbuffer(F.FRAMEBUFFER,F.DEPTH_ATTACHMENT,F.RENDERBUFFER,U.depth)),U.frame)}var W=null;function gn(e,t){return F.getExtension(`EXT_color_buffer_float`)?(W??={frame:F.createFramebuffer(),color:F.createTexture(),depth:F.createTexture()},(W.width!==e||W.height!==t)&&(Object.assign(W,{width:e,height:t}),F.bindTexture(F.TEXTURE_2D,W.color),F.texImage2D(F.TEXTURE_2D,0,F.RGBA16F,e,t,0,F.RGBA,F.HALF_FLOAT,null),F.texParameteri(F.TEXTURE_2D,F.TEXTURE_MIN_FILTER,F.LINEAR),F.texParameteri(F.TEXTURE_2D,F.TEXTURE_MAG_FILTER,F.LINEAR),F.texParameteri(F.TEXTURE_2D,F.TEXTURE_WRAP_S,F.CLAMP_TO_EDGE),F.texParameteri(F.TEXTURE_2D,F.TEXTURE_WRAP_T,F.CLAMP_TO_EDGE),F.bindTexture(F.TEXTURE_2D,W.depth),F.texImage2D(F.TEXTURE_2D,0,F.DEPTH_COMPONENT24,e,t,0,F.DEPTH_COMPONENT,F.UNSIGNED_INT,null),F.texParameteri(F.TEXTURE_2D,F.TEXTURE_MIN_FILTER,F.NEAREST),F.texParameteri(F.TEXTURE_2D,F.TEXTURE_MAG_FILTER,F.NEAREST),F.texParameteri(F.TEXTURE_2D,F.TEXTURE_WRAP_S,F.CLAMP_TO_EDGE),F.texParameteri(F.TEXTURE_2D,F.TEXTURE_WRAP_T,F.CLAMP_TO_EDGE),F.bindTexture(F.TEXTURE_2D,null),F.bindFramebuffer(F.FRAMEBUFFER,W.frame),F.framebufferTexture2D(F.FRAMEBUFFER,F.COLOR_ATTACHMENT0,F.TEXTURE_2D,W.color,0),F.framebufferTexture2D(F.FRAMEBUFFER,F.DEPTH_ATTACHMENT,F.TEXTURE_2D,W.depth,0)),W.frame):null}var G=null;function _n(e,t){G??=z(vt,yt,[`u_from`,`u_tonemap`,`u_grade`,`u_fine`,`u_adjust`,`u_vignette`,`u_vignetting`]),G&&(tn(),F.bindFramebuffer(F.FRAMEBUFFER,null),F.useProgram(G.program),F.bindTexture(F.TEXTURE_2D,t),R.i(G.at.u_from,0),R.i(G.at.u_tonemap,e.tonemap),R.f4(G.at.u_grade,[e.exposure,e.white,e.sharpness,0]),R.i2(G.at.u_fine,[+!!e.smooth,+!!e.dither]),R.f4(G.at.u_adjust,[+!!e.adjust,...e.adjust??[1,1,1]]),R.f4(G.at.u_vignette,[...e.vignette?.slice(0,3)??[0,0,0],+!!e.vignette]),R.f2(G.at.u_vignetting,[e.vignette?.[3]??0,e.vignette?.[4]??0]),F.drawArrays(F.TRIANGLES,0,3),F.bindTexture(F.TEXTURE_2D,null),F.depthMask(!0),F.useProgram(L.program))}var vn=null;function yn(e,t){if(vn?.width===e&&vn.height===t)return vn;vn&&(F.deleteTexture(vn.color),F.deleteTexture(vn.depth),F.deleteFramebuffer(vn.frame));let n=(n,r,i,a)=>{let o=F.createTexture();return F.bindTexture(F.TEXTURE_2D,o),F.texStorage2D(F.TEXTURE_2D,r,n,e,t),F.texParameteri(F.TEXTURE_2D,F.TEXTURE_MIN_FILTER,i),F.texParameteri(F.TEXTURE_2D,F.TEXTURE_MAG_FILTER,i),F.texParameteri(F.TEXTURE_2D,F.TEXTURE_WRAP_S,a),F.texParameteri(F.TEXTURE_2D,F.TEXTURE_WRAP_T,a),o},r=n(bt?F.RGBA16F:F.RGBA8,Math.floor(Math.log2(Math.max(e,t)))+1,F.LINEAR,F.REPEAT),i=n(F.DEPTH_COMPONENT24,1,F.NEAREST,F.CLAMP_TO_EDGE);F.bindTexture(F.TEXTURE_2D,null);let a=F.createFramebuffer();return F.bindFramebuffer(F.FRAMEBUFFER,a),F.framebufferTexture2D(F.FRAMEBUFFER,F.COLOR_ATTACHMENT0,F.TEXTURE_2D,r,0),F.framebufferTexture2D(F.FRAMEBUFFER,F.DEPTH_ATTACHMENT,F.TEXTURE_2D,i,0),vn={width:e,height:t,color:r,depth:i,frame:a}}var bn=null;function xn(e){bn??=F.createTexture(),F.activeTexture(F.TEXTURE1),F.bindTexture(F.TEXTURE_2D,bn),F.pixelStorei(F.UNPACK_FLIP_Y_WEBGL,!1),F.texImage2D(F.TEXTURE_2D,0,F.RGBA32F,e.width,e.width,0,F.RGBA,F.FLOAT,e.data),F.pixelStorei(F.UNPACK_FLIP_Y_WEBGL,!0),F.texParameteri(F.TEXTURE_2D,F.TEXTURE_MIN_FILTER,F.NEAREST),F.texParameteri(F.TEXTURE_2D,F.TEXTURE_MAG_FILTER,F.NEAREST),F.activeTexture(F.TEXTURE0)}var Sn=20,Cn=Sn/4,wn=new WeakMap,Tn=null;function En(e){let t=e.fresh?Tn??=F.createBuffer():wn.get(e.data),n=e.fresh||!t;t||wn.set(e.data,t=F.createBuffer()),F.bindBuffer(F.ARRAY_BUFFER,t),n&&F.bufferData(F.ARRAY_BUFFER,e.data,e.fresh?F.DYNAMIC_DRAW:F.STATIC_DRAW);for(let e=0;e<Cn;e++)F.enableVertexAttribArray(9+e),F.vertexAttribPointer(9+e,4,F.FLOAT,!1,80,e*16),F.vertexAttribDivisor(9+e,1)}function Dn(e,t,n){let r=Array.from({length:t},(t,r)=>{let i=r*Sn;return[e[i+3]*n[0]+e[i+7]*n[1]+e[i+11]*n[2],i]}).sort((e,t)=>t[0]-e[0]),i=new Float32Array(t*Sn);return r.forEach(([,t],n)=>i.set(e.subarray(t,t+Sn),n*Sn)),i}var On=[1,0,0,0,1,0,0,0,1],kn=[[0,0],[0,1],[1,0],[1,1]],An=new Float32Array(Mt.length*3),jn=new Float32Array(Mt.length*9),K=null;function Mn(e){if(e===K)return;K=e;let t=e.slice(0,rt),n=[0,0,0];for(let t of e)for(let e=0;e<3;e++)n[e]+=t.ambient[e];R.f3(I.u_ambient,n),R.i(I.u_count,t.length),t.length&&(R.f3(I.u_lightColor,t.flatMap(e=>e.color)),R.f4(I.u_lightPlace,t.flatMap(e=>[...e.position,e.kind])),R.f3(I.u_lightWay,t.flatMap(e=>e.direction)),R.f3(I.u_lightFade,t.flatMap(e=>e.fade)),R.f2(I.u_lightCone,t.flatMap(e=>[e.cone,e.inner])))}var q=null;function Nn(){R.f4(I.u_probing,q.probing),R.m3(I.u_probeTurn,q.probeTurn),R.f3(I.u_eye,q.eye),R.f4(I.u_fog,q.fog),R.f4(I.u_fogDepth,q.fogDepth),R.f4(I.u_fogHeight,q.fogHeight),R.f2(I.u_fogLet,q.fogLet),R.f(I.u_far,q.far),R.i(I.u_tonemap,q.tonemap),`u_view`in I&&(R.m4(I.u_view,q.view),R.m4(I.u_projection,q.projection),R.m4(I.u_seen,q.seen),R.m4(I.u_unprojected,q.unprojected),R.f3(I.u_looking,q.looking),R.f2(I.u_clips,q.clips))}var Pn=[`u_view`,`u_projection`,`u_seen`,`u_unprojected`,`u_looking`,`u_clips`,`u_screen`,`u_depth`,`u_white`],Fn=13,In=14,Ln=15,Rn=17,zn=[0,0,1,768,769,774,775,770,771,772,773,32769,32770,32771,32772,776],Bn=new Map;function Vn(...e){let t=e.join(` `),n=Bn.get(t);return n||(Bn.set(t,n=F.createTexture()),F.bindTexture(F.TEXTURE_2D,n),F.texImage2D(F.TEXTURE_2D,0,F.RGBA,1,1,0,F.RGBA,F.UNSIGNED_BYTE,new Uint8Array(e)),F.texParameteri(F.TEXTURE_2D,F.TEXTURE_MIN_FILTER,F.NEAREST),F.texParameteri(F.TEXTURE_2D,F.TEXTURE_MAG_FILTER,F.NEAREST)),n}function J(e,t){F.activeTexture(F.TEXTURE0+e),F.bindTexture(F.TEXTURE_2D,t),F.activeTexture(F.TEXTURE0)}var Hn=new WeakMap;function Un(e){let t=Hn.get(e);if(t!==void 0)return t;let{vertex:n,fragment:r}=ye({vertex:ot,fragment:st},e),i=z(n,r,[]);if(t=null,i){let n=e=>F.getUniformLocation(i.program,e);t={program:i.program,at:Object.fromEntries([...ct,...Pn].map(e=>[e,n(`qt_${e}`)])),own:new Map,told:null,shining:null},F.useProgram(t.program),R.i(t.at.u_map,0),R.i(t.at.u_bones,1),R.i(t.at.u_morphed,It),R.i(t.at.u_probe,Ft),R.i(t.at.u_mirror,Lt),Nt.forEach((e,n)=>e&&R.i(t.at[e],Pt[n])),R.i(t.at.u_screen,Fn),R.i(t.at.u_depth,In),R.i(t.at.u_white,Ln),e.samplers.forEach((e,t)=>R.i(n(e),Rn+t)),F.useProgram(L.program),J(Ln,Vn(255,255,255,255))}return Hn.set(e,t),t}function Wn(e,t){let n=Rn;for(let{name:r,type:i,value:a}of t){if(i===`sampler2D`){a?qt(a,n++):J(n++,Vn(0,0,0,255));continue}let t=e.own.get(r);t===void 0&&e.own.set(r,t=F.getUniformLocation(e.program,r)),t&&(i===`float`?R.f(t,a):i===`int`||i===`bool`?R.i(t,a):i===`vec2`?R.f2(t,a):i===`vec3`?R.f3(t,a):i===`vec4`?R.f4(t,a):i===`mat4`&&R.m4(t,a))}}function Gn(e){let{custom:t}=e.material;if(F.depthMask(e.hides),!t)return Xn(e);let n=Un(t.source);if(!n)return;let r=K;F.useProgram(n.program),I=n.at,n.told!==q&&(n.told=q,n.shining=null,Nn()),K=n.shining,Wn(n,t.uniforms),t.blend?(F.enable(F.BLEND),F.blendFuncSeparate(...t.blend.map(e=>zn[e]))):F.disable(F.BLEND),Xn(e),n.shining=K,K=r,I=L.at,F.useProgram(L.program)}var Kn=null,qn=null,Jn=null,Yn=new Float32Array(9);function Xn(e){let{shape:t,subset:n,world:r,material:i,opacity:a}=e,o=Ht(t);Mn(e.lights),F.bindVertexArray(o.array),R.m4(I.u_all,e.all),R.m4(I.u_world,r),R.m3(I.u_facing,e.bones?On:T(Yn,r));let s=!!e.bones&&o.jointed;R.i(I.u_skinned,+!!s),s&&xn(e.bones);let{morphs:c}=o;if(R.i(I.u_morphs,c?c.count:0),c!==Kn&&(Kn=c,F.activeTexture(F.TEXTURE0+It),F.bindTexture(F.TEXTURE_2D_ARRAY,c?.texture??null),F.activeTexture(F.TEXTURE0)),c){let t=new Float32Array(zt);(e.weights??[]).slice(0,c.count).forEach((e,n)=>t[n]=e),R.i4(I.u_morphAt,c.at),R.fv(I.u_morphBy,t)}R.f(I.u_opacity,a*i.opacity),(i!==qn||I!==Jn)&&(qn=i,Jn=I,Qn(i));let{instances:l}=e;R.i(I.u_instanced,+!!l),l&&R.m4(I.u_above,l.above),R.i(I.u_colors,i.colors&&o.colors||l?1:0),R.i(I.u_solid,i.solid||l&&!e.sheer?1:0),R.i(I.u_framed,+!!o.framed);let{mirror:u}=e,d=u&&Cr.get(u.key)?.cube||Rt;R.f2(I.u_mirroring,kn[(d===Rt?0:2)+ +!!u?.parallax]),d!==Rt&&(R.f3(I.u_mirrorAt,u.at),R.f3(I.u_mirrorMin,u.min),R.f3(I.u_mirrorMax,u.max)),d!==wr&&(wr=d,F.activeTexture(F.TEXTURE0+Lt),F.bindTexture(F.TEXTURE_CUBE_MAP,d),F.activeTexture(F.TEXTURE0));let f=!i.map&&!i.maps;f&&I.bare||(I.bare=f,Zn(i),R.f3(I.u_reads,An),R.m3(I.u_places,jn));let p=t.winding!==1!==ie(e.placed??r);if(F.frontFace(p?F.CCW:F.CW),i.cull===3?F.disable(F.CULL_FACE):(F.enable(F.CULL_FACE),F.cullFace(i.cull===2?F.FRONT:F.BACK)),!l)o.kind?F.drawElements(o.mode,n.count,o.kind,n.offset*o.size):F.drawArrays(o.mode,n.offset,n.count);else{En(l),o.kind?F.drawElementsInstanced(o.mode,n.count,o.kind,n.offset*o.size,l.count):F.drawArraysInstanced(o.mode,n.offset,n.count,l.count);for(let e=0;e<Cn;e++)F.disableVertexAttribArray(9+e)}}function Zn(e){An.fill(0),jn.fill(0);for(let t=0;t<Mt.length;t++){let n=Mt[t],r=n===`map`?e.map:e.maps?.[n];if(!r)continue;qt(r,Pt[t]);let i=t*3;An[i]=r.data?.linear?2:1,An[i+1]=r.channel??0,An[i+2]=+!!r.index;let a=r.transform,o=t*9;jn[o]=a[0],jn[o+1]=a[1],jn[o+3]=a[4],jn[o+4]=a[5],jn[o+6]=a[12],jn[o+7]=a[13],jn[o+8]=1}}function Qn(e){R.f(I.u_point,e.point),R.f4(I.u_color,e.color),R.f3(I.u_emissive,e.emissive),R.i(I.u_lit,+!!e.lit),R.i(I.u_principled,+!!e.principled),R.f(I.u_cutoff,e.cutoff),R.f(I.u_specular,e.specular),R.f(I.u_shine,e.shine??1),R.f(I.u_roughness,e.roughness??0),R.f(I.u_metalness,e.metalness),R.f(I.u_ior,e.ior),R.f(I.u_fresnel,e.fresnel),R.i(I.u_inverted,+!!e.inverted),R.f(I.u_bump,e.bump??1),R.f(I.u_occlusion,e.occlusion??1),R.f(I.u_coat,e.coat??0),R.f(I.u_coatRoughness,e.coatRoughness??0),R.f(I.u_coatBump,e.coatBump??1),R.f3(I.u_coatEdge,e.coatEdge??$n),R.f3(I.u_tint,e.tint??er),R.i(I.u_shiny,e.shiny===!1?0:1),R.i(I.u_glint,+!!e.glint),R.f2(I.u_edge,e.edge??tr),R.i(I.u_sided,+(e.cull===3))}var $n=[5,1,0],er=[1,1,1],tr=[1,0];function nr(e,t,n,r,i,a){if(e?.width===t&&e.height===n&&e.format===r&&e.filter===i&&e.wrap===a)return e;e&&(F.deleteTexture(e.texture),F.deleteFramebuffer(e.frame));let o=F.createTexture();F.bindTexture(F.TEXTURE_2D,o),F.texStorage2D(F.TEXTURE_2D,1,r,t,n),F.texParameteri(F.TEXTURE_2D,F.TEXTURE_MIN_FILTER,i),F.texParameteri(F.TEXTURE_2D,F.TEXTURE_MAG_FILTER,i),F.texParameteri(F.TEXTURE_2D,F.TEXTURE_WRAP_S,a),F.texParameteri(F.TEXTURE_2D,F.TEXTURE_WRAP_T,a),F.bindTexture(F.TEXTURE_2D,null);let s=F.createFramebuffer();return F.bindFramebuffer(F.FRAMEBUFFER,s),F.framebufferTexture2D(F.FRAMEBUFFER,F.COLOR_ATTACHMENT0,F.TEXTURE_2D,o,0),{texture:o,frame:s,width:t,height:n,format:r,filter:i,wrap:a}}var rr=[`u_input`,`u_depth`,`u_inputSize`,`u_outputSize`,`u_frame`,`u_clips`,`u_projection`,`u_unprojected`],ir=new WeakMap;function ar(e){let t=ir.get(e);if(t!==void 0)return t;let{vertex:n,fragment:r}=be(e),i=z(n,r,[]);if(t=null,i){let n=e=>F.getUniformLocation(i.program,e);t={program:i.program,at:Object.fromEntries(rr.map(e=>[e,n(`qt_${e}`)])),own:new Map},F.useProgram(t.program),R.i(t.at.u_input,0),R.i(t.at.u_depth,In),e.samplers.forEach((e,t)=>R.i(n(e),Rn+t))}return ir.set(e,t),t}var or=()=>({1:F.RGBA8,2:F.RGBA16F,3:F.RGBA16F,4:F.R8,5:F.R16F,6:F.R16F,7:F.R16F}),sr=new WeakMap;function cr(e,{name:t,format:n,filter:r,wrap:i,scale:a},o,s){sr.has(e)||sr.set(e,new Map);let c=sr.get(e),l=nr(c.get(t),Math.max(1,Math.round(o*a)),Math.max(1,Math.round(s*a)),or()[n]??F.RGBA16F,r===1?F.NEAREST:F.LINEAR,Ut[i]??F.CLAMP_TO_EDGE);return c.set(t,l),l}var lr=null,ur=0,dr=new Map;function fr(e,t,n,r,i,a){lr||(lr=F.createVertexArray(),F.bindVertexArray(lr),F.bindBuffer(F.ARRAY_BUFFER,F.createBuffer()),F.bufferData(F.ARRAY_BUFFER,new Float32Array([-1,-1,0,0,0,1,-1,0,1,0,-1,1,0,0,1,1,1,0,1,1]),F.STATIC_DRAW),F.enableVertexAttribArray(0),F.vertexAttribPointer(0,3,F.FLOAT,!1,20,0),F.enableVertexAttribArray(1),F.vertexAttribPointer(1,2,F.FLOAT,!1,20,12)),tn(),F.bindVertexArray(lr),ur++;let o=i.projection??k,s=w(o)??k;J(In,e.some(({passes:e})=>e.some(({source:e})=>e.depth))?W.depth:Vn(0,0,0,255));let c={texture:t,width:n,height:r,format:F.RGBA16F},l=0,u=0;for(let{uniforms:t,passes:d}of e){let e=or()[d.findLast(({output:e})=>!e)?.format]??c.format,f=`${l} ${e}`,p=nr(dr.get(f),n,r,e,F.LINEAR,F.CLAMP_TO_EDGE);dr.set(f,p);let m=!1;for(let{source:e,reads:l,set:f,output:h}of d){let d=ar(e);if(!d)continue;let g=h?cr(a,h,n,r):p;F.useProgram(d.program),Wn(d,t),Wn(d,f),u=Math.max(u,e.samplers.length);let _=c;for(let{buffer:t,sampler:i}of l){let o=t?cr(a,t,n,r):c,s=e.samplers.indexOf(i);o!==g&&(i?s>=0&&J(Rn+s,o.texture):_=o)}F.bindFramebuffer(F.FRAMEBUFFER,g.frame),F.viewport(0,0,g.width,g.height),F.clearColor(0,0,0,1),F.clear(F.COLOR_BUFFER_BIT),F.bindTexture(F.TEXTURE_2D,_.texture),R.f2(d.at.u_inputSize,[_.width,_.height]),R.f2(d.at.u_outputSize,[g.width,g.height]),R.f(d.at.u_frame,ur),R.f2(d.at.u_clips,[i.near??0,i.far??0]),R.m4(d.at.u_projection,o),R.m4(d.at.u_unprojected,s),F.drawArrays(F.TRIANGLE_STRIP,0,4),g===p&&(m=!0)}m&&(c=p,l=1-l)}for(let e=0;e<u;e++)J(Rn+e,null);return J(In,null),F.bindTexture(F.TEXTURE_2D,null),F.bindVertexArray(null),F.viewport(0,0,n,r),F.depthMask(!0),F.useProgram(L.program),c.texture}var pr=`#version 300 es
precision highp float;
uniform sampler2D u_from;
in vec2 v_at;
out vec4 fragColor;
${at}
void main() {
    vec4 read = texture(u_from, v_at);
    fragColor = vec4(tonemap(max(read.rgb, vec3(0.0))), read.a);
}
`,mr=null;function hr(e,t){mr??=z(vt,pr,[`u_from`,`u_tonemap`]),mr&&(tn(),F.bindFramebuffer(F.FRAMEBUFFER,null),F.useProgram(mr.program),F.bindTexture(F.TEXTURE_2D,e),R.i(mr.at.u_from,0),R.i(mr.at.u_tonemap,t),F.drawArrays(F.TRIANGLES,0,3),F.bindTexture(F.TEXTURE_2D,null),F.depthMask(!0),F.useProgram(L.program))}var gr=(e,t)=>e.custom?e.custom.through:e.blended||e.blend!==0||t*e.opacity<1||!!e.maps?.opacity||!e.solid&&(e.color[3]<1||!!e.map?.sheer);function _r(e,t,n,r,i,a,o){let s=w(n)??k;return{probing:[+!!t,t?t.levels-1:0,e.probe?.horizon??-1,e.probe?.exposure??0],probeTurn:e.probe?.turn??On,eye:n.slice(12,15),fog:e.fog?.color??it,fogDepth:e.fog?.depth??it,fogHeight:e.fog?.height??it,fogLet:e.fog?.through??it.slice(0,2),far:o,tonemap:i,view:s,projection:r,seen:O(r,s),unprojected:w(r)??k,looking:[-n[8],-n[9],-n[10]],clips:[a,o]}}function vr(e,t,{min:n,max:r}){let i=A(t,...n),a=A(t,...r),o=null,s=1/0;for(let t of e){if(i.some((e,n)=>t.min[n]>a[n]||e>t.max[n]))continue;let e=Math.hypot(...i.map((e,n)=>(e+a[n]-t.min[n]-t.max[n])/2));e<s&&(o=t,s=e)}return o}function yr(e,t,{min:n,max:r}){let i=(n[0]+r[0])/2,a=(n[1]+r[1])/2,o=(n[2]+r[2])/2,s=t[0]*i+t[4]*a+t[8]*o+t[12],c=t[1]*i+t[5]*a+t[9]*o+t[13],l=t[2]*i+t[6]*a+t[10]*o+t[14],u=t[3]*i+t[7]*a+t[11]*o+t[15];u!==1&&u!==0&&(s/=u,c/=u,l/=u);let d=e[2]*s+e[6]*c+e[10]*l+e[14],f=e[3]*s+e[7]*c+e[11]*l+e[15];return f===1||f===0?d:d/f}function br(e,{view:t,seen:n,looking:r},i){let a=[],o=[],s=[],c=i?[]:e.probes??[];for(let l of e.models){if(i&&!l.mirrored)continue;let{shape:u,materials:d,opacity:f,bones:p,weights:m}=l,h=l.bias??0,g=l.lights??e.lights,{instances:_}=l;if(_&&!_.count)continue;let v=p?k:_?.local??l.world,y=_?n:O(n,v),b=_?O(_.above,v):v;if(_?.sorted){let e=x(A(w(l.world)??k,...r));_={..._,data:Dn(_.data,_.count,e),fresh:!0}}let{subsets:ee}=u;for(let e=0;e<ee.length;e++){let n=ee[e],r=d[Math.min(e,d.length-1)];if(!r||r.waiting)continue;let i=-yr(t,b,n)+Math.sign(h)*h*h,te=gr(r,f)||!!_?.sheer,x=!!r.custom?.source.screen,S=r.custom?r.custom.depth:r.depth,C=te&&!x?S===1:S!==2,w=l.mirrors&&c.length?vr(c,b,n):null;(x?o:te?s:a).push({shape:u,subset:n,world:v,all:y,material:r,opacity:f,distance:i,bones:p,weights:m,lights:g,instances:_,placed:b,sheer:te,hides:C,mirror:w})}}if(!i)for(let n of e.paints??[])s.push({paint:n,distance:-A(t,...n.at)[2]});return a.sort((e,t)=>e.distance-t.distance),o.sort((e,t)=>t.distance-e.distance),s.sort((e,t)=>t.distance-e.distance),{solid:a,reading:o,clear:s}}function xr({solid:e,reading:t,clear:n},r,i){r.depth?F.enable(F.DEPTH_TEST):F.disable(F.DEPTH_TEST),F.depthFunc(F.LEQUAL),F.disable(F.BLEND);for(let t of e)Gn(t);for(let e of t)Gn(e);F.enable(F.BLEND);for(let e of n){if(e.paint){F.depthMask(!1);let t=F.getParameter(F.CURRENT_PROGRAM);e.paint({gl:F,view:i.view,projection:i.projection,tonemap:i.tonemap,bound:qt}),F.useProgram(t);continue}let{blend:t}=e.material;t===1?F.blendFuncSeparate(F.ONE,F.ONE,F.ONE,F.ONE):t===2?F.blendFuncSeparate(F.DST_COLOR,F.ZERO,F.ONE,F.ONE):F.blendFunc(F.ONE,F.ONE_MINUS_SRC_ALPHA),Gn(e),F.enable(F.BLEND)}F.depthMask(!0),F.bindVertexArray(null)}var Sr=[[0,0,-1,0,-1,0,-1,0,0],[0,0,1,0,-1,0,1,0,0],[1,0,0,0,0,1,0,-1,0],[1,0,0,0,0,-1,0,1,0],[1,0,0,0,-1,0,0,0,-1],[-1,0,0,0,-1,0,0,0,1]],Cr=new WeakMap,wr;function Tr(e,t,n,r){if(V??=z(lt,pt,en),on??=z(lt,ht,[`u_from`,`u_few[0]`,`u_count`,`u_side`]),!V||!on)return;let{across:i}=e,a=Cr.get(e.key);a&&a.across!==i&&(F.deleteTexture(a.raw),F.deleteTexture(a.cube),F.deleteRenderbuffer(a.depth),F.deleteFramebuffer(a.frame),F.deleteFramebuffer(a.blurring),a=null,wr=void 0);let o=ce(90,1,1,1e4),s=Sr.map(i=>{let a=[i[0],i[1],i[2],0,i[3],i[4],i[5],0,i[6],i[7],i[8],0,...e.at,1],s=_r(n,r,a,o,0,1,1e4);return{told:s,eye:a,...br(t,s,!0)}}),c=`${e.turn} ${r&&n.sky?1:0} ${s[0].solid.length+s[0].reading.length+s[0].clear.length}`;a&&e.once&&a.there===c||(a||(a={across:i,raw:Qt(i,Math.floor(Math.log2(i))+1),cube:Qt(i,dn),depth:F.createRenderbuffer(),frame:F.createFramebuffer(),blurring:F.createFramebuffer()},F.bindRenderbuffer(F.RENDERBUFFER,a.depth),F.renderbufferStorage(F.RENDERBUFFER,F.DEPTH_COMPONENT24,i,i),F.bindFramebuffer(F.FRAMEBUFFER,a.frame),F.framebufferRenderbuffer(F.FRAMEBUFFER,F.DEPTH_ATTACHMENT,F.RENDERBUFFER,a.depth),Cr.set(e.key,a)),a.there=c,J(Fn,Vn(0,0,0,255)),J(In,Vn(0,0,0,255)),s.forEach(({told:t,eye:s,...c},l)=>{F.bindFramebuffer(F.FRAMEBUFFER,a.frame),F.framebufferTexture2D(F.FRAMEBUFFER,F.COLOR_ATTACHMENT0,F.TEXTURE_CUBE_MAP_POSITIVE_X+l,a.raw,0),F.viewport(0,0,i,i),F.depthMask(!0),F.clearColor(...e.clear),F.clear(F.COLOR_BUFFER_BIT|F.DEPTH_BUFFER_BIT),r&&n.sky&&pn(r,n,o,s,0),q=t,Nn(),K=null,xr(c,n,t)}),tn(),F.activeTexture(F.TEXTURE0+B),F.bindTexture(F.TEXTURE_CUBE_MAP,a.raw),F.generateMipmap(F.TEXTURE_CUBE_MAP),F.bindFramebuffer(F.FRAMEBUFFER,a.blurring),cn(a.raw,a.cube,i,dn),F.activeTexture(F.TEXTURE0),F.depthMask(!0),F.useProgram(L.program))}function Er(e,t,n,r=0){let i=window.devicePixelRatio||1,a=Math.round(e.width*i),o=Math.round(e.height*i);if(a<=0||o<=0||!Ot())return t.width=t.height=0,!1;if(F.isContextLost())return!1;P.width!==a&&(P.width=a),P.height!==o&&(P.height=o),Kt++,qn=null;let{environment:s}=e,c=s.probe?fn(s.probe.map):null,l=s.grade&&gn(a,o)?s.grade:null,u=s.effects?.length&&gn(a,o)?s.effects:null,d=!!(l||u),f=d&&s.tonemap!==0?-1:s.tonemap,p=hn(a,o,s.samples,d?F.RGBA16F:F.RGBA8);F.bindFramebuffer(F.FRAMEBUFFER,p??(d?W.frame:null)),F.viewport(0,0,a,o),F.depthMask(!0);let[m,h,g,_]=s.clear;if(F.clearColor(...mn([m,h,g],f).map(e=>e*_),_),F.clear(F.COLOR_BUFFER_BIT|F.DEPTH_BUFFER_BIT),F.activeTexture(F.TEXTURE0+Ft),F.bindTexture(F.TEXTURE_CUBE_MAP,c?.cube??Rt),F.activeTexture(F.TEXTURE0),e.camera){let t=D(e.camera);c&&s.sky&&pn(c,s,e.projection,t,f);let n=_r(s,c,t,e.projection,f,e.near??0,e.far??0),r=br(e,n,!1),{solid:i}=r,l=[...i,...r.reading,...r.clear],u=new Set(l.map(({mirror:e})=>e).filter(Boolean));if(u.size){for(let t of u)Tr(t,e,s,c);F.bindFramebuffer(F.FRAMEBUFFER,p??(d?W.frame:null)),F.viewport(0,0,a,o)}q=n,Nn(),K=null;let v=l.filter(({material:e})=>e?.custom?.source.screen||e?.custom?.source.depth),y=v.length?yn(a,o):null;if(y){J(Fn,Vn(0,0,0,255)),J(In,Vn(0,0,0,255)),F.bindFramebuffer(F.FRAMEBUFFER,y.frame),F.depthMask(!0),F.clearColor(m*_,h*_,g*_,_),F.clear(F.COLOR_BUFFER_BIT|F.DEPTH_BUFFER_BIT),c&&s.sky&&pn(c,s,e.projection,t,-1),q={...n,tonemap:-1},Nn(),K=null,s.depth?F.enable(F.DEPTH_TEST):F.disable(F.DEPTH_TEST),F.depthFunc(F.LEQUAL),F.disable(F.BLEND);for(let e of i)Gn(e);F.depthMask(!0),F.bindFramebuffer(F.FRAMEBUFFER,p??(d?W.frame:null));let r=v.some(({material:e})=>e.custom.source.mips);F.activeTexture(F.TEXTURE0+In),F.bindTexture(F.TEXTURE_2D,y.depth),F.activeTexture(F.TEXTURE0+Fn),F.bindTexture(F.TEXTURE_2D,y.color),r&&F.generateMipmap(F.TEXTURE_2D),F.texParameteri(F.TEXTURE_2D,F.TEXTURE_MIN_FILTER,r?F.LINEAR_MIPMAP_LINEAR:F.LINEAR),F.activeTexture(F.TEXTURE0),q=n,Nn(),K=null}xr(r,s,n)}p&&(F.bindFramebuffer(F.READ_FRAMEBUFFER,p),F.bindFramebuffer(F.DRAW_FRAMEBUFFER,d?W.frame:null),F.blitFramebuffer(0,0,a,o,0,0,a,o,F.COLOR_BUFFER_BIT|(u?F.DEPTH_BUFFER_BIT:0),F.NEAREST),F.bindFramebuffer(F.FRAMEBUFFER,null));let v=u?fr(u,W.color,a,o,e,t):d?W.color:null;return l?_n(l,v):u&&hr(v,s.tonemap),r&&Zt(t,a,o,r),!F.isContextLost()&&(n.show(P.transferToImageBitmap()),!0)}function Dr(){let e=0,t=!1;return{wait:t=>e-t>1?e-t:0,drew(n,r){let i=r-n;e=t&&i>Or?r+Math.min(i,kr):0,t=i>Or}}}var Or=50,kr=1e3,Ar=8,jr=(e,t,n=null)=>Math.min(t,n==null?e+Ar:Math.max(e,n)),Mr=(e,t)=>t-e>Ar;function Nr(e,t){let n=!0,r=typeof document<`u`&&document.visibilityState===`hidden`,i=()=>n&&!r,a=e=>{let n=i();e(),!n&&i()&&t()},o=typeof IntersectionObserver==`function`?new IntersectionObserver(e=>{let t=e[e.length-1];t&&a(()=>n=t.isIntersecting)}):null;o?.observe(e);let s=()=>a(()=>r=document.visibilityState===`hidden`);return typeof document<`u`&&document.addEventListener(`visibilitychange`,s),{seen:i,end(){o?.disconnect(),typeof document<`u`&&document.removeEventListener(`visibilitychange`,s)}}}var Pr=new URLSearchParams(globalThis.location?.search??``).get(`view3d`),Fr=()=>Rr()??(globalThis.navigator?.gpu&&Oe()?`wgpu`:`js`),Ir=()=>void 0,Lr=()=>{let e=Ir();return e&&(e===`js`||Oe())?e:void 0},Rr=()=>Pr??Lr(),zr=null;function Br(){return zr??=Promise.resolve(globalThis.navigator?.gpu?.requestAdapter()).then(e=>!!e).catch(()=>!1),zr}var Vr=Object.assign({}),Hr=()=>!Rr()&&!!Vr[`./wgpu/ljos_web_3d.js`]&&typeof globalThis.WebGL2RenderingContext==`function`&&Oe();async function Ur(e){if(e.ok)return e.headers.get(`content-type`)?.split(`;`)[0].trim()===`application/wasm`?WebAssembly.compileStreaming(e):WebAssembly.compile(await e.arrayBuffer())}var Wr=null;function Gr(e){if(Wr||Fr()!==`wgpu`)return;let t=Vr[`./wgpu/ljos_web_3d.js`];if(!t||!e)return;let n=e=>e?ge(e).then(Ur):void 0,r=()=>(t().catch(()=>{}),ke(()=>import(`./drawn-LnoKFGc7.js`),__vite__mapDeps([0,1,2,3,4,5,6,7,8,9,10,11,12,13]),import.meta.url).catch(()=>{}),typeof e==`string`?n(e):e.then(n));Wr=(Rr()?r():Br().then(e=>e?r():void 0)).catch(()=>void 0)}function Kr(){return Wr??Promise.resolve(void 0)}var qr=Object.assign({}),Jr=null,Yr=null,Xr=null;async function Zr(){let e=qr[`./wgpu/ljos_web_3d.js`];if(!e)throw Error(`View3D: the renderer is not built (mise run build:wasm-3d)`);({drawnModels:Yr}=await ke(()=>import(`./drawn-LnoKFGc7.js`),__vite__mapDeps([0,1,2,3,4,5,6,7,8,9,10,11,12,13]),import.meta.url));let t=await e(),n=await Kr();({memory:Xr}=await t.default(n&&{module_or_path:n})),t.onPanic(()=>ni=!0),Y=t.propNames(),Jr=t}var Y=null,X=null,Qr=new Set;function $r(e){if(!(e instanceof WebAssembly.RuntimeError))return!1;if(!X){X=`the renderer stopped: ${e}`,console.error(`View3D: ${X}`);for(let e of Qr)e()}return!0}function Z(e,t){if(X)return t;try{return e()}catch(e){if($r(e))return t;throw e}}var ei=Promise.resolve(),ti=null,ni=!1;async function ri(e,t,n){let r,i=new Promise((e,t)=>r=t),a=e=>{let{error:t}=e;t instanceof WebAssembly.RuntimeError&&(ni||/ljos_web_3d/.test(t.stack))&&(e.preventDefault(),ti=`the renderer trapped as it made a view: ${t}`,r(Error(ti)))};addEventListener(`error`,a);try{return await Promise.race([Jr.View3d.create(e,t,n),i])}finally{removeEventListener(`error`,a)}}var ii=4294967295,ai=[`number`,`boolean`,`color`,`vector`,`quaternion`,`url`,`object`,`objects`,`slots`,`authored`,`matrices`,`snippets`,`passes`,`table`,`arrivals`,`pictureId`,`geometryId`,`tableId`],Q=Object.fromEntries(ai.map((e,t)=>[e,t])),oi=65536,si=Symbol(`threw`),ci=(e,t)=>{if(Object.is(e,t))return e!==si;if(!ArrayBuffer.isView(e)||!ArrayBuffer.isView(t)||e.constructor!==t.constructor||e.length!==t.length)return!1;for(let n=0;n<e.length;n++)if(!Object.is(e[n],t[n]))return!1;return!0},li=(e,t)=>[`x`,`y`,`z`].some(n=>i(t,`${e}$${n}`)?.explicit()),ui=(e,t)=>!!i(e,t)?.explicit()||li(t,e),di=e=>e&&typeof e.length==`number`&&typeof e!=`string`&&!e.$type,fi=e=>e==null?[]:di(e)?Array.from(e):[e],pi=new WeakMap,mi=0;function hi(e){let t=pi.get(e);return t===void 0&&pi.set(e,t=++mi),t}function gi(e){let t=e.naturalWidth??e.videoWidth??e.width,n=e.naturalHeight??e.videoHeight??e.height,r=new OffscreenCanvas(t,n).getContext(`2d`,{willReadFrequently:!0});return r.drawImage(e,0,0),{width:t,height:n,pixels:new Uint8Array(r.getImageData(0,0,t,n).data.buffer)}}var _i=new WeakMap;function vi(e){let t=_i.get(e);return t||_i.set(e,t=gi(e)),t}var yi=new WeakMap;function bi(e){let t=yi.get(e);if(!t){let{width:n,height:r,pixels:i}=e,a=new Uint8Array(i.length);for(let e=0;e<r;e++)a.set(i.subarray(e*n*4,(e+1)*n*4),(r-1-e)*n*4);yi.set(e,t={width:n,height:r,pixels:a})}return t}var xi=e=>typeof e==`number`?[e]:e,Si=({name:e,type:t,value:n})=>({name:e,type:t,value:Float32Array.from(xi(n))}),Ci=e=>e.filter(({type:e})=>e!==`sampler2D`).map(Si),wi=e=>e.$type.chain.some(e=>e.typeName===`SceneEffectEnvironment`);function Ti(e){let t=new Uint8Array(e.reduce((e,t)=>e+t.byteLength,0)),n=0;for(let r of e)t.set(new Uint8Array(r.buffer,r.byteOffset,r.byteLength),n),n+=r.byteLength;return t}var Ei=class{constructor(e,t,n,r,i){this.view=e,this.setArrivals=t,this.count=n,this.ask=r,this.lose=i,this.handles=new Map([[e,0]]),this.objectsBy=new Map([[0,e]]),this.pixelReads=new WeakMap,this.reading=0,this.next=1,this.asked=new Map,this.grown=new Set,this.unsteady=new Set,this.crossed=0,this.again=!1,this.unmet=new WeakMap}note(e,t,n=0){if(this.again)return;this.crossed++;let r=this.asked.get(e);r||this.asked.set(e,r=new Set);let i=t*oi+n;r.has(i)||(r.add(i),this.grown.add(e))}readAgain(e){let t=this.asked.get(e),n=new Map;if(!t)return n;this.again=!0;try{for(let r of t)try{n.set(r,this[ai[Math.floor(r/oi)]](e,r%oi))}catch{n.set(r,si)}}finally{this.again=!1}return n}handle(e){let t=this.handles.get(e);return t!==void 0||(t=this.unmet.get(e),t===void 0&&(t=this.next++,this.again&&this.unmet.set(e,t)),this.again)||(this.unmet.delete(e),this.handles.set(e,t),this.objectsBy.set(t,e)),t}drop(e){let t=this.objectsBy.get(e);this.objectsBy.delete(e),this.handles.delete(t),this.asked.delete(e),this.grown.delete(e),this.unsteady.delete(e)}chain(e){let t=this.objectsBy.get(e),n=t.$type.chain.map(e=>e.typeName);return t.$drawnAs&&n.push(t.$drawnAs),n.includes(`SceneEffectEnvironment`)?[...n,`ExtendedSceneEnvironment`]:n}number(e,t){this.note(e,Q.number,t);let n=this.objectsBy.get(e),r=Y[t],a=n.$told;if(a&&r in a)return Number(a[r]);if(r===`x`||r===`y`||r===`z`)return!i(n,r)?.explicit()&&!ui(n,`position`)?void 0:Number(n[r]);if(r===`refreshTurn`)return n.$asked?.[0]()??0;if(wi(n))return r in n?Number(n[r]):void 0;let o=i(n,r);if(!o?.explicit())return;let s=Number(o.get());return Number.isNaN(s)?void 0:s}boolean(e,t){this.note(e,Q.boolean,t);let n=this.objectsBy.get(e);if(wi(n))return Y[t]in n?!!n[Y[t]]:void 0;let r=i(n,Y[t]);return r?.explicit()?!!r.get():void 0}color(e,t){this.note(e,Q.color,t);let n=this.objectsBy.get(e);if(wi(n)){if(!(Y[t]in n))return;let{r:e,g:r,b:i,a}=u(n[Y[t]]);return Float32Array.of(e,r,i,a)}let r=i(n,Y[t]);if(!r?.explicit())return;let{r:a,g:o,b:s,a:c}=u(r.get());return Float32Array.of(a,o,s,c)}vector(e,t){this.note(e,Q.vector,t);let n=this.objectsBy.get(e),r=Y[t];if(r===`position`||!ui(n,r))return;let{x:i,y:a,z:o}=n[r];return Float32Array.of(i,a,o)}quaternion(e,t){this.note(e,Q.quaternion,t);let n=i(this.objectsBy.get(e),Y[t]);if(!n?.explicit())return;let{x:r,y:a,z:o,scalar:s}=n.get();return Float32Array.of(r,a,o,s)}url(e,t){this.note(e,Q.url,t);let n=i(this.objectsBy.get(e),Y[t]);if(!n?.explicit())return;let r=n.get();return r==null?void 0:String(r)}object(e,t){this.note(e,Q.object,t);let n=i(this.objectsBy.get(e),Y[t])?.get();return n?.$type?this.handle(n):void 0}objects(e,t){this.note(e,Q.objects,t);let n=this.objectsBy.get(e),r=Y[t],a;return a=r===`data`&&n===this.view?S(n.$scene):r===`data`&&n.$particles?[...S(n),...Yr(n,this,()=>this.view.environment?.tonemapMode??1,()=>this.eye())]:r===`data`&&n.$spatial!==void 0?S(n):fi(i(n,r)?.get()),Uint32Array.from(a.filter(e=>e?.$type).map(e=>this.handle(e)))}eye(){let e=t=>{for(let n of t){let t=n.$projection?n:e(S(n));if(t)return t}return null};return(this.view.camera??e(S(this.view.$scene)))?.$world()??null}slots(e,t){this.note(e,Q.slots,t);let n=fi(i(this.objectsBy.get(e),Y[t])?.get());return Uint32Array.from(n.map(e=>e?.$type?this.handle(e):ii))}authored(e,t){return this.note(e,Q.authored,t),ui(this.objectsBy.get(e),Y[t])}matrices(e,t){this.note(e,Q.matrices,t);let n=fi(i(this.objectsBy.get(e),Y[t])?.get());return Float32Array.from(n.flatMap(e=>e?[e.m11,e.m21,e.m31,e.m41,e.m12,e.m22,e.m32,e.m42,e.m13,e.m23,e.m33,e.m43,e.m14,e.m24,e.m34,e.m44]:[1,0,0,0,0,1,0,0,0,0,1,0,0,0,0,1]))}shown(e,t=this.objectsBy.get(e).$texture?.()){if(!t||t.view&&!t.element.$drawn)return null;if(!t.data&&!t.view&&t.element){let{element:e}=t,n=e.naturalWidth??e.videoWidth??e.width,r=e.naturalHeight??e.videoHeight??e.height;if(!n||!r)return null}return t.data||t.element?t:null}pictureId(e){this.note(e,Q.pictureId);let t=this.objectsBy.get(e).$texture?.();!this.again&&(t?.live||t?.view)&&this.unsteady.add(e);let n=this.shown(e,t);if(n)return n.view?hi(n.down?bi(n.element.$drawn):n.element.$drawn):n.live?this.again?++mi:hi(this.liveRead(n.element)):hi(n.data??n.element)}liveRead(e){let t=this.pixelReads.get(e);if(t?.reading===this.reading)return t;let n={...gi(e),reading:this.reading};return this.pixelReads.set(e,n),n}picture(e){let t=this.shown(e);if(!t)return;let{data:n}=t;if(n){let{width:e,height:r,pixels:i,format:a}=n,o=n.baked&&n.sides===6?n.levels?.map(Ti):void 0;return{width:e,height:r,depth:n.depth??0,pixels:new Uint8Array(i.buffer,i.byteOffset,i.byteLength),format:pe[a],opaque:!t.sheer,baked:o}}return t.view?{...t.down?bi(t.element.$drawn):t.element.$drawn,opaque:!t.sheer}:t.live?{...this.liveRead(t.element),opaque:!t.sheer}:{...vi(t.element),opaque:!t.sheer}}geometryId(e){this.note(e,Q.geometryId);let t=this.objectsBy.get(e).$held?.();return t?.stride>0?hi(t):void 0}geometry(e){return this.objectsBy.get(e).$held?.()}tableId(e){this.note(e,Q.tableId);let t=this.objectsBy.get(e).$table?.();return t?hi(t.data):void 0}table(e){return this.note(e,Q.table),this.objectsBy.get(e).$table?.()}samplers(e,t){return t.filter(({type:e})=>e===`sampler2D`).map(({name:t})=>{let n=e[t],r=n?.enabled?n.texture:null;return{name:t,texture:r?.$type?this.handle(r):ii}})}snippets(e){this.note(e,Q.snippets);let t=this.objectsBy.get(e),n=(e,n)=>String(e??``)?ve(e,t):String(n??``),r=n(t.vertexShader,t.__vertexShaderCode),i=n(t.fragmentShader,t.__fragmentShaderCode),{uniforms:a,waiting:o}=xe(t,M);if(!(r===null||i===null||o))return{vertex:r,fragment:i,shaded:t.shadingMode!==0,uniforms:Ci(a),textures:this.samplers(t,a),sourceBlend:t.sourceBlend,sourceAlphaBlend:t.sourceAlphaBlend,destinationAlphaBlend:t.destinationAlphaBlend,destinationBlend:t.destinationBlend,depthDraw:t.depthDrawMode,cullMode:t.cullMode}}passes(e){this.note(e,Q.passes);let t=this.objectsBy.get(e),{uniforms:n,passes:r,waiting:i}=t.$passes();if(i)return;let a=[],o=e=>{let t=a.findIndex(({name:t})=>t===e.name);return t<0&&(t=a.push(e)-1),t};return{uniforms:Ci(n),textures:this.samplers(t,n),passes:r.map(e=>{let t=e.reads.filter(({buffer:e})=>e),n=t.find(({sampler:e})=>!e);return{vertex:e.source.vertex,fragment:e.source.fragment,set:Ci(e.set),reads:t.filter(({sampler:e})=>e).map(({buffer:e,sampler:t})=>({sampler:t,buffer:o(e)})),input:n?o(n.buffer):void 0,output:e.output?o(e.output):void 0,leaves:e.format}}),buffers:a}}arrivals(e){return this.note(e,Q.arrivals),this.count()}arrived(){this.setArrivals(e=>e+1)}async fetched(e){let t=d(e),n=this.view.$ahead,r=n?.refused(t);if(r)throw r.told??r;let i=fe(t);if(await i.done,i.failed)throw i.failed.told??i.failed;return le(t,i,n),new Uint8Array(i.bytes)}report(e,t){console.warn(`${this.view.$type.typeName}: ${e}: ${t}`)}loaderStatus(e,n,r){let i=this.objectsBy.get(e);n&&this.view.$ahead?.done(we(()=>i.$named?.())),(i.status!==n||i.errorString!==r)&&queueMicrotask(()=>{i.status=n,i.errorString=r,t()})}request(){this.ask()}lost(e){this.lose(e)}},Di=3,Oi=6e4,ki=[],Ai=!1,$=null,ji=new Set;function Mi(e){if($||Ai)return $;Ai=!0,setTimeout(()=>Ai=!1);let t=performance.now();return ki=ki.filter(e=>t-e<Oi),ki.push(t),ki.length>Di&&($=`the GPU was lost: ${e}`),$}var Ni=new Set,Pi=null,Fi=e=>{Ni.add(e),Pi||(Pi=new MessageChannel,Pi.port1.onmessage=()=>{Ni.clear(),Pi.port1.close(),Pi=null},Pi.port2.postMessage(0))};function Ii(e,t,n,r,i){let[o,s]=_e(null,e.$owner),[c,l]=_e(0,e.$owner),[u,d]=_e(0,e.$owner),f=new Set,p=new Map,[m,h]=_e(0,e.$owner),g=new Map,_=Ce(e.$owner??null,()=>Te(e=>({owner:De(),end:e}))),v=!1,y=0,b=!1,ee=Nr(t,()=>{v&&!y&&!O&&k()}),te=!1,x=!1,S=!1,C=!!r&&!i,w=()=>C&&!!D?.isContextLost(),T=t.$view3d={renderer:`wgpu`,backend:null,view:e,frames:0,held:0,get due(){return v&&(x||ee.seen()||T.frames===0)},builds:0,lost:0,reads:0,pieces:0,objects:()=>M.objectsBy.size,error:null,probe:null,memory:()=>Xr?.buffer.byteLength??0};e.$view=()=>(x||!v||y||O||E||queueMicrotask(k),x=!0,!t.$drawn&&!w()&&Z(()=>o()?.again()),S?0:u());let ne=Dr(),E=0,D=null,O=null,re=0,ie=null,ae=()=>{let e=document.timeline?.currentTime;return ie!==null&&e!=null&&ie===e},k=e=>{if(y=0,E=0,b||X||!v||w()||!x&&T.frames>0&&!ee.seen())return;if(e===void 0&&ae()){T.held++,y=requestAnimationFrame(k);return}let r=performance.now(),i=ne.wait(r);if(i)return void(E=setTimeout(k,i));if(!O){if(v=!1,Z(()=>o()?.frame(),!1)){T.frames++;let e=performance.now();n(r,e),T.probe?.(`draw`,r,e),x&&(t.$drawn=gi(t),ie=document.timeline?.currentTime??null,Fi(T),d(e=>e+1))}O=D?.fenceSync(D.SYNC_GPU_COMMANDS_COMPLETE,0)??null,O?(oe=r,se=performance.now(),A=fe,le()):ne.drew(r,performance.now())}},oe=0,se=0,A=!1,ce=()=>D.isContextLost()||D.getSyncParameter(O,D.SYNC_STATUS)===D.SIGNALED,le=()=>{clearTimeout(re),re=0;let e=performance.now();if(!ce()){se=e,A=fe,re=setTimeout(le,4),ue&&ve();return}D.deleteSync(O),O=null;let t=jr(se,e,A?pe:null);ue=Mr(se,e),T.probe?.(`gpu`,oe,t),ne.drew(oe,t),v&&!y&&k()},ue=!1,de=0,fe=!1,pe=1/0,me=0,he=new MessageChannel;he.port1.onmessage=()=>{fe=!1,O&&le()};let ge=new ResizeObserver(()=>{ge.unobserve(t),b||(fe=!0,pe=1/0,he.port2.postMessage(0),O&&le())}),ve=()=>{de||b||(de=requestAnimationFrame(e=>{de=0,fe&&(pe=e),fe=!1,ge.observe(t),O&&le();let n=O||T.due||T.frames!==me;me=T.frames,ue&&n&&ve()}))},ye=()=>{if(!(v||X)){if(v=!0,!Ni.has(T))return void queueMicrotask(k);T.held++,y=requestAnimationFrame(k)}},be=e=>{r?(b=!0,ji.delete(N),r(te),d(e=>e+1)):(T.error=e,console.error(`View3D: ${T.error}`))},xe=null,Se=!1,j=null,Oe=e=>{let t=j;if(!(b||X)){if(C)return void queueMicrotask(()=>Ae(`its GPU was lost: ${e}`));if(!t)return void(xe??=e);ke(t,e)}},ke=(t,n)=>{xe=null,Se=!1,j=null,s(null),queueMicrotask(()=>Z(()=>t.free()));for(let e of g.values())e();g.clear(),f.clear(),p.clear();let r=Mi(n);if(r)return void be(r);T.lost++,M=new Ei(e,l,c,ye,Oe),Re()},M=new Ei(e,l,c,ye,Oe),N=()=>{b||(Be(),r(te),d(e=>e+1))};r&&ji.add(N);let Ae=e=>{b||(console.warn(`View3D: drawn by the JavaScript renderer, as wgpu could not draw it: ${e}`),N())},je=()=>Ae(`its WebGL 2 context was lost`);C&&t.addEventListener(`webglcontextlost`,je);let Me=()=>{C&&queueMicrotask(()=>Ae(X)),T.error=X,v=!1,y&&cancelAnimationFrame(y),y=0,clearTimeout(E),E=0};X?Me():Qr.add(Me);let Ne=e=>{g.get(e)?.();let t=Ce(_.owner,()=>Te(t=>{let n=null;return Ee(()=>{S=!0;try{return M.readAgain(e)}finally{S=!1}},t=>{let r=n;if(n=t,!r)return;let i=p.get(e);for(let[n,a]of t)r.has(n)&&ci(r.get(n),a)||(i||p.set(e,i=new Set),i.add(n));i&&h(e=>e+1)}),t}));g.set(e,t)},Pe=e=>{g.get(e)?.(),g.delete(e)},Fe=(e,t)=>[Math.max(1,Math.round(e*devicePixelRatio)),Math.max(1,Math.round(t*devicePixelRatio))];[t.width,t.height]=we(()=>Fe(e.width,e.height));let Ie=!1,Le=e=>!r||Ie||b?!1:(Ae(e),!0),Re=()=>{ei=ei.then(async()=>{if(b)return;if(xe=null,$)return void be($);if(i&&!await Br()){if(b)return;b=!0,ji.delete(N),i(),d(e=>e+1);return}if(X)return void Le(X);if(ti)throw Error(ti);if(Jr||await Zr(),X)return void Le(X);te=!0;let e=await ri(t,M,T.backend===`webgpu`);if(b)return void Z(()=>e.free());if(X||(T.backend=Z(()=>e.backend(),null),X))return void(Z(()=>e.free()),Le(X));if(T.backend===`webgl2`&&(D=t.getContext(`webgl2`)),xe!==null)return void ke(e,xe);j=e,Ie=!0,s(()=>e)}).catch(async e=>{if($r(e))return void Le(X);if(C&&b)return;let t=!$&&T.lost&&!await navigator.gpu?.requestAdapter().catch(()=>null);if(!t&&!$&&!b&&e?.name===`NoWebGpu`&&!Se)Se=!0,Re();else if(t||$){$??=`the GPU was lost, and none is to be had again: ${e?.message??e}`;for(let e of[...ji])e();b||be($)}else Le(String(e?.message??e))||(T.error=String(e?.message??e),console.error(`View3D: ${T.error}`))})};Re(),a(()=>({view:o(),width:e.width,height:e.height}),({view:e,width:t,height:n})=>{e&&!w()&&Z(()=>e.resize(...Fe(t,n)))}),a(()=>{let e=o();if(m(),!e||w())return null;let t=T.probe?performance.now():0;M.reading++,M.crossed=0;for(let e of M.unsteady)f.add(e);M.unsteady.clear();let n=[];for(let[e,t]of p)if(!f.has(e))for(let r of t)n.push(e,Math.floor(r/oi),r%oi);p.clear();let r=Uint32Array.from(f);f.clear();let i=new Map;for(let e of r){let t=M.asked.get(e);t&&i.set(e,t),M.asked.delete(e)}let a;S=!0;try{a=we(()=>Z(()=>e.build(r,Uint32Array.from(n)),null))}finally{S=!1}if(!a)return null;T.builds++,T.reads=M.crossed,T.pieces=Z(()=>e.pieces(),T.pieces);for(let[e,t]of i){let n=M.asked.get(e);n?.size===t.size&&[...n].every(e=>t.has(e))&&M.grown.delete(e)}let s=[...M.grown];return M.grown.clear(),{from:t,left:a,grown:s,marked:r}},e=>{if(e){for(let t of e.left)Pe(t),M.drop(t);for(let t of e.grown)Ne(t);for(let t of e.marked)M.asked.has(t)||Pe(t);T.probe?.(`sync`,e.from,performance.now())}});let ze=!1;function Be(){if(ze)return;ze=!0,b=!0,ee.end(),ji.delete(N),Qr.delete(Me),t.removeEventListener(`webglcontextlost`,je);for(let e of g.values())e();g.clear(),_.end(),y&&cancelAnimationFrame(y),y=0,clearTimeout(E),E=0,clearTimeout(re),re=0,de&&cancelAnimationFrame(de),de=0,ge.disconnect(),he.port1.close(),O&&D.deleteSync(O),O=null;let e=j;j=null,e&&(s(null),Z(()=>e.free()))}return Be}var Li=new CSSStyleSheet;Li.replaceSync(`.qq-view3d { position: absolute; left: 0; top: 0; width: 100%; height: 100%; pointer-events: none; }`),document.adoptedStyleSheets.push(Li);function Ri(e){return e.$given??=g(e,()=>{if(!e.visible)return null;let t=null,n=null,r=null,i=!1;if(e.$model){let n=e.$shape();n&&(t={node:e,shape:n,world:e.$world(),bones:e.$bones(),weights:e.$weights(),bias:Number(e.depthBias)||0,instances:e.$instances(),materials:e.$materials().map(zi),mirrors:!!e.receivesReflections,mirrored:!!e.castsReflections})}else e.$light?n=e.$light():e.$mirror?r=e.$mirror():e.$camera&&(i=!0);return{node:e,opacity:e.opacity,model:t,light:n,probe:r,camera:i,unread:!!e.$unread?.(),inside:S(e).map(Ri)}}),e.$given()??null}function zi(e){return e?.$material?(e.$drawn??=g(e,()=>e.$material()),e.$drawn()??null):null}function Bi(e){let t=[],n=[],r=[],i=[],a=[],o=[],s=null,c=(e,l)=>{if(!e)return;let{node:u}=e;e.unread&&o.push(u),(u.$model||u.$paint)&&a.push(u);let d=l*e.opacity;e.model?t.push({...e.model,opacity:d}):e.light?n.push(e.light):e.probe?i.push(e.probe):e.camera&&(s??=u);let f=u.$paint?.(d);f&&r.push(f);for(let t of e.inside)c(t,d)},l=S(e.$scene).map(Ri);e.importScene?.$spatial&&l.push(Ri(e.importScene));for(let e of l)c(e,1);if(n.some(e=>e.scope)){let e=new Set(n.map(e=>e.scope)),r=[],i=0,a=o=>{if(!o)return;let s=e.has(o.node);s&&r.push(o.node),o.model&&(t[i++].lights=n.filter(e=>!e.scope||r.includes(e.scope)));for(let e of o.inside)a(e);s&&r.pop()};for(let e of l)a(e)}return{models:t,lights:n,paints:r,probes:i,declared:a,loaders:o,camera:s}}var Vi=2;function Hi(e,{models:t,probes:n,declared:r}){let i=e.environment;return i?.fog?.$fog?.()||i?.lightProbe||[].concat(i?.effects??[]).some(e=>e&&!e.$kind)||n.length||t.some(({opacity:e,materials:t})=>t.some(t=>t?.solid&&(e<1||t.opacity<1)))?!0:r.some(e=>e.$paint||e.skin||e.skeleton||e.geometry?.$held?.().attributes.some(({componentType:e})=>e===Vi)?!0:e.$materials().some(e=>{if(e?.$custom)return!0;let t=zi(e);return t?[t.map,...Object.values(t.maps??{})].some(e=>e?.data&&e.data.format!==`RGBA8`):!1}))}function Ui(e){let t=new Set,n=new Set;for(let{node:r,shape:i,opacity:a}of Bi(e).models)t.add(i),a>.01&&Wi(r)&&n.add(i);let r=[],i=(e,a)=>{let o=e.$model&&e.pickable?e.$shape():null;o&&t.has(o)&&r.push({node:e,shape:o,exact:n.has(o),placed:e.$world(),instances:e.$instances()});let s=a&&e.visible!==!1;if(s&&e.$picks)for(let t of e.$picks())r.push({...t,exact:!0,instances:null});for(let t of S(e))i(t,s)};for(let t of S(e.$scene))i(t,!0);return e.importScene?.$spatial&&i(e.importScene,!0),r}function Wi(e){for(let t=e;t;t=t.parent)if(t.pickable)return!0;return!1}function Gi(e,t,n){let r=e.$seeing(),{width:i,height:a}=e,o=a-n;if(!r||!(t>=0&&t<i&&o>=0&&o<a))return null;let s=r.$projection(i,a),c=(t/(i/2)-1)/s[0],l=(o/(a/2)-1)/s[5],u=r.$world(),d=!!r.$flat;return{origin:d?A(u,c,l,0):A(u,0,0,0),direction:x(ee(ne(u),d?0:c,d?0:l,-1))}}var Ki=e=>[Number(e?.x)||0,Number(e?.y)||0,Number(e?.z)||0];function qi(e,t){return t?we(()=>tt(Ui(e),t.origin,t.direction)):[]}var Ji=()=>new h(0,0,0);function Yi(e){return e?{objectHit:e.node,itemHit:null,distance:Math.sqrt(e.distance),instanceIndex:e.instance,hitType:1,uvPosition:new p(e.uv[0],e.uv[1]),scenePosition:v(e.scene),position:v(e.local),normal:v(e.normal),sceneNormal:v(e.sceneNormal)}:{objectHit:null,itemHit:null,distance:0,instanceIndex:-1,hitType:0,uvPosition:new p(0,0),scenePosition:Ji(),position:Ji(),normal:Ji(),sceneNormal:Ji()}}var Xi=o(`View3D`,_,{properties:{camera:null,environment:null,importScene:null,renderMode:0,renderFormat:0,extensions:void 0,explicitTextureWidth:0,explicitTextureHeight:0},enums:{Offscreen:0,Underlay:1,Overlay:2,Inline:3},methods:{get scene(){return this.$scene},get renderStats(){return this.$stats},get effectiveTextureSize(){return{width:this.width,height:this.height}},mapFrom3DScene(e){let t=this.$seeing(),{width:n,height:r}=this;if(!t||!(n>0)||!(r>0))return Ji();let i=t.$seen(e,n,r);return new h(i.x*n,i.y*r,i.z)},mapTo3DScene(e){let t=this.$seeing(),{width:n,height:r}=this;return!t||!(n>0)||!(r>0)?Ji():t.$place(new h(e.x/n,e.y/r,e.z),n,r)},pick(e,t){return Yi(qi(this,we(()=>Gi(this,Number(e),Number(t))))[0])},pickAll(e,t){return qi(this,we(()=>Gi(this,Number(e),Number(t)))).map(Yi)},rayPick(e,t){return Yi(qi(this,{origin:Ki(e),direction:Ki(t)})[0])},rayPickAll(e,t){return qi(this,{origin:Ki(e),direction:Ki(t)}).map(Yi)},setTouchpoint(){},bakeLightmap(){},rebuildExtensionList(){}},setup(e,t){let n=()=>{let e=document.createElement(`canvas`);return e.className=`qq-view3d`,e.width=e.height=0,e},r=n();e.$node.append(r);let o=()=>{let e=n();r.replaceWith(e),r=e},s=e.$scene=c(null,()=>ae({}));Object.defineProperties(s,{$static:{get:()=>e.$static},$extra:{get:()=>e.$extra},$track:{value:()=>e.$track()}}),`environment`in t||i(e,`environment`).provide(c(null,()=>de({})));let l=null;e.$seeing=()=>e.camera??l;let u=null,d=ea(e.$stats=c(null,()=>Zi({}))),f=De(),p=!1;f&&j(()=>p=!0);let m=!0,[h,g]=_e(0,e.$owner);Fr()===`wgpu`?_(Rr()?void 0:()=>Ce(f,y)):y();function _(t,n){e.$canvas={element:r},e.$view=()=>0;let i=Rr()?void 0:e=>Ce(f,()=>{m=!1,n?.gaveUp(),e&&o(),y()}),s=Ii(e,r,(e,t)=>{n?.drew(),d(e,t)},i,t);De()&&j(s),a(()=>({camera:e.camera??Bi(e).camera,width:e.width,height:e.height}),({camera:e,width:t,height:n})=>{l=e,e&&Object.assign(e,{$width:t,$height:n})})}function v(t,i){let s=r;r=n(),s.before(r);let c=()=>s.remove();j(c),e.$ahead=i;let l=()=>{i.end(),e.$ahead=null};j(l);let u=!1;_(void 0,{drew:c,gaveUp(){u=!0,c(),l(),queueMicrotask(()=>{p||t()})}});let d=e.$view;e.$view=e=>(h(),d(e)),a(()=>{let t=Bi(e);return{alone:Hi(e,t),named:t.loaders.map(e=>e.$named())}},({alone:e,named:n})=>{i.keep(n),e&&!u&&queueMicrotask(()=>{p||u||(u=!0,t(),Ce(f,()=>{o(),y()}),g(e=>e+1))})})}function y(){Te(b)}function b(t){let n=!1,i=me(),o=!1,s=Se(r),c=Nr(r,()=>{u!==null&&!g&&!_&&b()}),h=r.$view3d={renderer:`js`,backend:`webgl2`,frames:0,held:0,builds:0,error:null,probe:null,view:e,get due(){return n||u!==null&&(w!==0||c.seen()||h.frames===0)}},g=0,_=0,y=Dr(),b=()=>{if(!Ni.has(h))return void queueMicrotask(te);h.held++,g=requestAnimationFrame(()=>{g=0,te()})},ee=Et(()=>{!u&&T&&(u=T,b())});De()&&j(()=>{o||i.end(),ee(),c.end(),g&&cancelAnimationFrame(g),clearTimeout(_)});let te=()=>{if(clearTimeout(_),_=0,n||u===null||!w&&h.frames>0&&!c.seen())return;let e=performance.now(),t=y.wait(e);if(t)return void(_=setTimeout(te,t));let i=u;u=null;let a=Er(i,r,s,w);T=i,w&&(Fi(h),S(e=>e+1));let o=performance.now();a&&(d(e,o),h.frames++),h.probe?.(`draw`,e,o),y.drew(e,o)},[x,S]=_e(0,e.$owner),C=!1,w=0,T=null;e.$canvas={element:r},e.$view=e=>{let t=e?2:1;return w&t||(w|=t,!u&&T&&(b(),u=T)),C?0:x()},a(()=>{let e=h.probe?performance.now():0;C=!0;try{return E()}finally{C=!1,h.builds++,h.probe?.(`sync`,e,performance.now())}},e=>{n||(l=e.camera,e.camera&&Object.assign(e.camera,{$width:e.width,$height:e.height}),e.turn&&m?(m=!1,n=!0,queueMicrotask(ne)):(u||b(),u={...e,camera:e.eye}))});function ne(){p||(o=!0,t(),i.hand(),u=null,Ce(f,()=>Te(e=>v(e,i))),S(e=>e+1))}function E(){let{width:t,height:r}=e,a=Bi(e),{models:o,lights:s,paints:c,probes:l,loaders:u,camera:d}=a,f=e.camera??d,p=!1;if(!n){i.sighting();let t=m&&u.length>0&&!Hi(e,a)&&Hr()?u.map(e=>e.$ready(i)):[];i.sighted(),t.includes(null)||(p=t.includes(!0),p||i.spend())}return{width:t,height:r,camera:f,turn:p,models:o,lights:s,paints:c,probes:l,eye:f?.$world()??null,projection:f?.$projection(t,r)??null,far:f?.clipFar??0,near:f?.clipNear??0,environment:(e.environment??de).$environment?.()??ta}}}}}),Zi=o(`RenderStats`,e,{properties:{fps:0,frameTime:0,renderTime:0,renderPrepareTime:0,syncTime:0,maxFrameTime:0,extendedDataCollectionEnabled:!1,drawCallCount:0,drawVertexCount:0,imageDataSize:0,meshDataSize:0,renderPassCount:0,renderPassDetails:``,textureDetails:``,meshDetails:``,pipelineCount:0,materialGenerationTime:0,effectGenerationTime:0,pipelineCreationTime:0,vmemAllocCount:0,vmemUsedBytes:0,graphicsApiName:`OpenGL`,lastCompletedGpuTime:0},methods:{releaseCachedResources(){}}}),Qi=200,$i=1e3;function ea(e){let t=performance.now(),n=0,r=0,a=0,o=Qi,s=!0;return(c,u)=>{let d=u-t;t=u,o+=d;let f={};o>=Qi&&(o-=Qi,Object.assign(f,{frameTime:d,renderTime:u-c})),s?s=!1:(n++,r=Math.max(r,d),a+=d),a>=$i&&(a-=$i,Object.assign(f,{fps:n,maxFrameTime:r}),n=r=0);let p=!1;for(let t in f)i(e,t).write(f[t])&&(p=!0);p&&l()}}var ta={clear:[0,0,0,0],probe:null,sky:!1,blur:0,samples:0,tonemap:1,depth:!0};export{Ie as a,Re as i,Gr as n,Fe as o,Ue as r,je as s,Xi as t};