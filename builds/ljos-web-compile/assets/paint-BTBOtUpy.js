import{T as e,f as t,m as n,x as r}from"./mesh-BHvat6PD.js";import{Dt as i}from"./solid-CRoHUv34.js";import{jt as a}from"./object-BV0wWhOR.js";import{s as o}from"./values-bxriiyF4.js";import{b as s}from"./guard-EAeKdWEO.js";var c=new Set,[l,u]=s(0);function d(e){c.add(e),u(e=>e+1),i(()=>{c.delete(e),u(e=>e+1)})}function f(){return l(),c}var p=e=>e.parent?.$particles?e.parent:null,m=e=>e==null?[]:Array.isArray(e)?e:[e],h=e=>[Number(e?.x)||0,Number(e?.y)||0,Number(e?.z)||0],g=[`x`,`y`,`z`];function _(e,t=g,n=o){let r=e.map(e=>{let r=Object.create(n.prototype);for(let n of t){let t=`${e}$${n}`;Object.defineProperty(r,n,{get(){return a(this.$self,t).get()},set(e){a(this.$self,t).set(e)},enumerable:!0})}return[e,r]});return e=>{for(let[t,n]of r)e.$groups[t]=Object.create(n,{$self:{value:e}})}}function v(e,t,n){let r=e^Math.imul(t+1,2654435761)^Math.imul(n+1,2246822507)|0;return r=Math.imul(r^r>>>16,2146121005),r=Math.imul(r^r>>>15,2221713035),r^=r>>>16,(r>>>0)/4294967296}var y=(e,t,n)=>v(e,t,n)*2-1;function b(e,r){let i=t(e.$world());return i?n(i,r.$world()):r.$world()}var x=`#version 300 es
layout(location = 0) in vec2 a_corner;
layout(location = 1) in vec3 a_place;
layout(location = 2) in vec4 a_turn;
layout(location = 3) in vec4 a_color;
layout(location = 4) in vec4 a_look;
uniform mat4 u_world;
uniform mat4 u_view;
uniform mat4 u_projection;
uniform int u_mode;
out vec2 v_at;
out vec4 v_color;
out vec4 v_look;
flat out float v_row;
uniform float u_facing;

vec3 turned(vec4 q, vec3 v) {
  return v + 2.0 * cross(q.yzw, cross(q.yzw, v) + q.x * v);
}

void main() {
  v_color = a_color;
  v_look = a_look;
  if (u_mode == 2) {
    // A point of a line, to one side of it by half its width: across the
    // line in the system, or across what the eye sees of that.
    v_at = a_corner;
    v_row = fract(sin(a_look.x * 12.9898) * 43758.5453);
    vec4 seen = u_view * u_world * vec4(a_place + (1.0 - u_facing) * a_turn.xyz * a_turn.w, 1.0);
    vec3 across = (transpose(inverse(u_view * u_world)) * vec4(a_turn.xyz, 0.0)).xyz;
    across.z = 0.0;
    // Qt's own sum, which makes nothing of a point that has no way across
    // it, whichever way it is to face: nor is anything drawn that has such a
    // point for a corner, as a line's first is until it has a second.
    seen.xyz += normalize(across) * a_turn.w * u_facing;
    gl_Position = u_projection * seen;
    return;
  }
  v_at = a_corner + 0.5;
  // Which row of the colour table is its: Qt's own sum, of how many are
  // drawn before it.
  v_row = fract(sin(float(gl_InstanceID) * 12.9898) * 43758.5453);
  vec3 across = vec3(a_corner * a_look.x, 0.0);
  vec4 place = u_world * vec4(a_place, 1.0);
  if (u_mode == 0) place.xyz += turned(a_turn, across);
  place = u_view * place;
  // Before the eye it is turned the other way round, as Qt has it.
  if (u_mode == 1) place.xyz += turned(vec4(a_turn.x, -a_turn.yzw), across);
  gl_Position = u_projection * place;
}`,S=`#version 300 es
precision highp float;
uniform sampler2D u_picture;
uniform sampler2D u_table;
uniform bool u_pictured;
uniform bool u_tabled;
uniform bool u_straight;
uniform float u_frames;
uniform float u_blend;
uniform float u_opacity;
uniform int u_tonemap;
in vec2 v_at;
in vec4 v_color;
in vec4 v_look;
flat in float v_row;
out vec4 color;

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
    c = max(vec3(0.0), c - 0.004);
    return (c * (6.2 * c + 0.5)) / (c * (6.2 * c + 1.7) + 0.06);
  }
  if (u_tonemap == 4) return toScreen(filmic(c * 2.0) / filmic(vec3(11.2)));
  return c;
}

vec4 pictured(float frame) {
  vec4 texel = texture(u_picture, vec2(clamp(frame / u_frames, 0.0, 1.0) + v_at.x / u_frames, v_at.y));
  return vec4(toLinear(texel.rgb), texel.a);
}

void main() {
  vec4 tint = v_color;
  if (u_tabled) {
    // The nearest of the table, and none from over its edge.
    ivec2 size = textureSize(u_table, 0);
    vec4 texel = texelFetch(u_table, min(ivec2(vec2(fract(v_look.y), v_row) * vec2(size)), size - 1), 0);
    tint *= vec4(toLinear(texel.rgb), texel.a);
  }
  if (u_pictured) {
    // How far through the frames it is, as Qt works it out: through one
    // fewer when one frame goes over into the next, so that the last is
    // reached and nothing after it.
    float frame = (u_frames - u_blend) * v_look.w;
    float between = fract(frame);
    tint *= mix(pictured(frame - between), pictured(frame - between + 1.0), between * u_blend);
  }
  float alpha = tint.a * u_opacity;
  color = vec4(tonemap(tint.rgb) * (u_straight ? 1.0 : alpha), alpha);
}`,C=[`u_world`,`u_view`,`u_projection`,`u_mode`,`u_facing`,`u_picture`,`u_table`,`u_pictured`,`u_tabled`,`u_straight`,`u_frames`,`u_blend`,`u_opacity`,`u_tonemap`],w=17,T=new WeakMap;function E(e){let t=T.get(e);if(t!==void 0)return t;let n=e.createProgram();for(let[t,r]of[[e.VERTEX_SHADER,x],[e.FRAGMENT_SHADER,S]]){let i=e.createShader(t);e.shaderSource(i,r),e.compileShader(i),e.getShaderParameter(i,e.COMPILE_STATUS)||console.warn(`ParticleSystem3D: ${e.getShaderInfoLog(i)}`),e.attachShader(n,i),e.deleteShader(i)}if(e.linkProgram(n),!e.getProgramParameter(n,e.LINK_STATUS))return console.warn(`ParticleSystem3D: ${e.getProgramInfoLog(n)}`),T.set(e,null),null;let r={};for(let t of C)r[t]=e.getUniformLocation(n,t);let i=e.createVertexArray();e.bindVertexArray(i),e.bindBuffer(e.ARRAY_BUFFER,e.createBuffer()),e.bufferData(e.ARRAY_BUFFER,new Float32Array([-.5,-.5,.5,-.5,-.5,.5,.5,.5]),e.STATIC_DRAW),e.enableVertexAttribArray(0),e.vertexAttribPointer(0,2,e.FLOAT,!1,0,0);let a=e.createBuffer();e.bindBuffer(e.ARRAY_BUFFER,a),[[1,3,0],[2,4,3],[3,4,7],[4,4,11]].forEach(([t,n,r])=>{e.enableVertexAttribArray(t),e.vertexAttribPointer(t,n,e.FLOAT,!1,60,r*4),e.vertexAttribDivisor(t,1)});let o=e.createVertexArray();e.bindVertexArray(o);let s=e.createBuffer();e.bindBuffer(e.ARRAY_BUFFER,s),[[0,2,0],[1,3,2],[2,4,5],[3,4,9],[4,4,13]].forEach(([t,n,r])=>{e.enableVertexAttribArray(t),e.vertexAttribPointer(t,n,e.FLOAT,!1,68,r*4)}),e.bindVertexArray(null);let c=e.createTexture();return e.bindTexture(e.TEXTURE_2D,c),e.texImage2D(e.TEXTURE_2D,0,e.RGBA,1,1,0,e.RGBA,e.UNSIGNED_BYTE,new Uint8Array([255,255,255,255])),e.texParameteri(e.TEXTURE_2D,e.TEXTURE_MIN_FILTER,e.NEAREST),T.set(e,t={program:n,at:r,squares:i,rows:a,ribbons:o,corners:s,blank:c}),t}var D=1,O=2,k=1,A=2,j=3,M=1,N=2,P=3,F=4,I=0,L=2,R=Math.fround;function z(e,t,n,r){let i=Math.max(1,Math.floor(e.frameCount)),a=e.animationDirection,o=0;if(e.randomStart)o=R(v(t,n.index,24));else if(i>1&&e.frameIndex>0){let t=Math.min(Math.floor(e.frameIndex),i-1);o=R(a===F?t/R(i-1+1e-4):t/i)}let s=R(n.life/1e3);if(e.duration>0){let r=R(e.durationVariation/1e3);s=Math.max(R(.001),R(R(e.duration/1e3)+R(r-R(2*v(t,n.index,25)*r))))}let c=R(R(r)/s),l=R(.9999),u=o;return a===M?u=R(R(o+l-c%1)%1):a===N?u=Math.abs(R(R(1+R(o+c))%2)-1):a===P?u=Math.abs(R(Math.abs(R(1+R(R(o+l)%1-c)))%2)-1):a!==F&&(u=R(R(o+c)%1)),Math.min(l,Math.max(0,u))}function B(e,t){let{sortMode:n}=e;if(n!==k&&n!==A)return t;let r=Math.max(1,Math.floor(e.maxAmount)),i=e.$last,a=n===k?e=>(i-e.place+r)%r:e=>(e.place-i+r)%r;return[...t].sort((e,t)=>a(e)-a(t))}function V([e,t,n]){let r=Math.PI/360,[i,a,o,s,c,l]=[Math.cos(e*r),Math.sin(e*r),Math.cos(t*r),Math.sin(t*r),Math.cos(n*r),Math.sin(n*r)],[u,d,f,p]=[i*o,a*o,i*s,a*s];return[u*c-p*l,d*c+f*l,f*c-d*l,u*l+p*c]}function H(t,n){let r=t.sprite,i=r?.$texture?.()??null;if(r&&!i)return null;let a=t.colorTable?.$texture?.()??null,o=t.$alive();if(!o.length)return null;let s=i?t.spriteSequence:null,c=n.$seed(),l=Number(t.particleScale)||0,u=[Number(t.offsetX)||0,Number(t.offsetY)||0],d=B(t,o),f=new Float32Array(d.length*15);return d.forEach((t,n)=>{let{datum:r}=t,i=n*15;f[i]=t.x+u[0]*t.scale,f[i+1]=t.y+u[1]*t.scale,f[i+2]=t.z,f.set(V(t.aligned?e(t.turn):[t.rx,t.ry,t.rz]),i+3),f[i+7]=r.r/255,f[i+8]=r.g/255,f[i+9]=r.b/255,f[i+10]=t.a/255,f[i+11]=t.scale*l,f[i+12]=r.life>0?Math.min(1,Math.max(0,t.seconds*1e3/r.life)):0,f[i+14]=s?z(s,c,r,t.seconds):0}),{rows:f,count:d.length,map:i,table:a,frames:s?Math.max(1,Math.floor(s.frameCount)):1,blended:!!s?.interpolate,blend:t.blendMode,mode:+!!t.billboard,far:t.sortMode===j}}var U=e=>Math.min(1,Math.max(0,e)),W=(e,t)=>[e[0]-t[0],e[1]-t[1],e[2]-t[2]],G=(e,t)=>[e[1]*t[2]-e[2]*t[1],e[2]*t[0]-e[0]*t[2],e[0]*t[1]-e[1]*t[0]],K=e=>{let t=Math.hypot(...e);return t>1e-6?e.map(e=>e/t):[0,0,0]};function q([e,t]){let n=e*Math.PI/180,r=t*Math.PI/180;return Math.abs(n)<=1e-5&&Math.abs(r)<=1e-5?[0,0,-1]:[Math.sin(r),-Math.sin(n)*Math.cos(r),Math.cos(n)*Math.cos(r)]}var J=()=>({position:[0,0,0],size:0,color:[0,0,0,0],tangent:[0,0,0],binormal:[0,0,0],length:0}),Y=Object.freeze({position:[0,0,0],rotation:[0,0,0],color:[0,0,0,0],size:0,age:0,frame:-1});function ee(e,t,n,r){let i=e.current,a=e.count?e.points[i]:null;if(a&&n>1&&Math.hypot(...W(a.position,t.position))<(e.limit>=0?e.limit/(n-1):r))return;e.count<n&&e.count++,a&&(i=(i+1)%n),e.current=i;let o=e.points[i],s=q(t.rotation);if(o.color=t.color,o.size=t.size,a&&n===1){let n=W(a.position,t.position),i=Math.hypot(...n),c=K(n),l=e.limit>=0?e.limit:r;o.position=t.position.map((e,t)=>e+l*c[t]),o.length+=i,o.tangent=c,o.binormal=G(s,c)}else o.position=[...t.position],o.length=0;if(a&&a!==o){let n=W(a.position,t.position),r=Math.hypot(...n);a.tangent=n.map(e=>e/r),o.length=r+a.length,o.binormal=G(s,a.tangent),a.binormal=e.count===1?o.binormal:K(a.binormal.map((e,t)=>e+o.binormal[t]))}}function X(e,t,n,r,i,a){let{points:o,limit:s}=t,c=t.current,l=W(o[c].position,e.position),u=Math.hypot(...l),d={position:e.position,size:e.size*i,color:[e.color[0],e.color[1],e.color[2],e.color[3]*n],binormal:G(q(e.rotation),K(l)),length:0},f=o[c].length+u,p=-1;if(a===I&&(d.length=f,f=0),a===L){if(s>0)p=-1/s;else{let e=(c+1+r-t.count)%r,n=o[c].length-o[e].length;t.count<r&&(n+=u),Math.abs(n)>1e-5&&(p=-1/n)}}let m=[d],h=d,g=0,_=d,v=0,y=0,b=o[c].length+u;for(;v<t.count&&(s<0||y<s);v++){let e=o[c];if(e.size*i>0){if(_={position:[...e.position],size:e.size*i,color:[e.color[0],e.color[1],e.color[2],e.color[3]*n],binormal:e.binormal,length:(f-e.length)*p},s>=0){let t=b-e.length;if(b=e.length,y+t>s){let n=y+t-s;_.position=_.position.map((t,r)=>t-e.tangent[r]*n),_.length-=n*p,t-=n}y+=t}h=_,g=c}else _={...h,size:0};m.push(_),c=c?c-1:r-1}for(;v<r;v++)m.push(_={...h,size:0,length:0});return h===_&&s<0&&r>1&&(h.position=h.position.map((e,t)=>e-o[g].tangent[t]*u),a!==L&&(h.length-=u*p)),m}function Z(t,n,r){let i=t.sprite,a=i?.$texture?.()??null,o=t.colorTable?.$texture?.()??null,s=t.$alive(),c=n.$seed(),l=Number(t.particleScale)||0,u=Math.max(1,Math.floor(t.segmentCount)),d=Math.max(0,Number(t.lengthDeltaMin)||0),{length:f,lengthVariation:p,texcoordMode:m}=t,h=Math.max(0,Math.floor(t.eolFadeOutDuration)),g=a?t.spriteSequence:null,_=g?Math.max(1,Math.floor(g.frameCount)):1,y=[Number(t.offsetX)||0,Number(t.offsetY)||0],b=Math.fround(r/1e3);t.$pieces!==u&&(t.$trails=[],t.$fading=[],t.$pieces=u,t.$traced=void 0);let x=t.$trails;if(t.$traced!==r&&n.$begun){t.$traced=r;let n=new Map;for(let e of s)n.set(e.place,e);let i=t.$data;for(let r=0;r<i.length;r++){let a=i[r];if(!a)continue;let o=x[r];o?.datum!==a&&(o=x[r]={datum:a,head:o?.head??Y,count:0,current:0,limit:f>0?Math.max(0,f+p*(v(c,a.index,26)-.5)):-1,shown:!0,points:Array.from({length:u},J)});let s=n.get(r);if(!s){b>a.end&&o.head.age>0&&h>0&&o.count>0&&(t.$fading.push({head:o.head,begin:b,end:b+h*.001,count:o.count,current:o.current,limit:o.limit,points:o.points}),o.points=Array.from({length:u},J),o.limit=-1,o.shown=!1),o.count=0,o.current=0,o.head.size>0&&(o.head=Y);continue}let l={position:[s.x+y[0]*s.scale,s.y+y[1]*s.scale,s.z],rotation:s.aligned?e(s.turn):[s.rx,s.ry,s.rz],color:[a.r/255,a.g/255,a.b/255,s.a/255],size:s.scale,age:a.life>0?U(s.seconds*1e3/a.life):0,frame:g?z(g,c,a,s.seconds):0},m=l.size>0||o.head.size>0;o.head=l,m&&ee(o,l,u,d)}t.$fading=t.$fading.filter(e=>b>=e.begin&&b<e.end)}if(i&&!a)return null;let S=[];for(let e of x)e?.count&&e.shown&&S.push({points:X(e.head,e,1,u,l,m),head:e.head});for(let e of t.$fading)S.push({points:X(e.head,e,1-(b-e.begin)*1e3/h,u,l,m),head:e.head});if(!S.length)return null;let C=a?.element,w=C?C.naturalHeight||C.videoHeight||C.height:0,T=C?C.naturalWidth||C.videoWidth||C.width:0,E=Number(t.texcoordMultiplier)||0;return{lines:S,map:a,table:o,blend:t.blendMode,fade:1-U(Number(t.alphaFade)||0),grow:Math.min(2,Math.max(0,Number(t.scaleMultiplier)||0)),stretch:(m===L?_:l===0?0:_/l)*E*(w>0&&T>0?w/T:1),frames:_,blended:!!g?.interpolate,facing:+!!t.billboard}}function te(e){let t=e.lines[0].points.length,n=new Float32Array(e.lines.length*(t+1)*2*w),r=0,i=0,a=(t,a,o,s,c,l)=>{n[r]=t.length*e.stretch,n[r+1]=s,n.set(t.position,r+2),n.set(t.binormal,r+5),n[r+8]=(s-.5)*c,n[r+9]=t.color[0],n[r+10]=t.color[1],n[r+11]=t.color[2],n[r+12]=l,n[r+13]=i+o,n[r+14]=a.age,n[r+16]=a.frame,r+=w};for(let{points:n,head:r}of e.lines){let o=1,s=1;n.forEach((n,i)=>{let c=n.size*o,l=n.color[3]*s;i===0&&a(n,r,i,0,c,l),a(n,r,i,0,c,l),a(n,r,i,1,c,l),i===t-1&&a(n,r,i,1,c,l),o*=e.grow,s*=e.fade}),i+=t}return n}function Q(e,n){let i=r(t(e),-n[2],-n[6],-n[10]),a=Math.hypot(...i);return a>0?i.map(e=>e/a):[0,0,0]}function $(e,t){let{rows:n,count:r}=e,i=new Float32Array(r);for(let e=0;e<r;e++){let r=e*15;i[e]=t[0]*n[r]+t[1]*n[r+1]+t[2]*n[r+2]}let a=Array.from(i.keys()).sort((e,t)=>i[t]-i[e]),o=new Float32Array(n.length);return a.forEach((e,t)=>o.set(n.subarray(e*15,(e+1)*15),t*15)),o}function ne(e,t){return e.$line?Z(e,t,t.$upTo()):H(e,t)}function re(e,t){let n=[],r=null;for(let t of e.$members().particles){if(!t.$sprite)continue;t.$line&&(r??=e.$upTo());let i=t.$line?Z(t,e,r):H(t,e);i&&n.push(i)}if(!n.length)return null;let i=e.$world(),a=({gl:e,view:r,projection:a,tonemap:o,bound:s})=>{let c=E(e);if(!c)return;let{at:l}=c;e.useProgram(c.program),e.uniformMatrix4fv(l.u_world,!1,i),e.uniformMatrix4fv(l.u_view,!1,r),e.uniformMatrix4fv(l.u_projection,!1,a),e.uniform1i(l.u_tonemap,o),e.uniform1f(l.u_opacity,t),e.uniform1i(l.u_picture,0),e.uniform1i(l.u_table,1),e.disable(e.CULL_FACE);for(let t of n){e.uniform1i(l.u_tabled,+!!t.table),t.table&&s(t.table);let n=t.table?e.getParameter(e.TEXTURE_BINDING_2D):c.blank;if(e.activeTexture(e.TEXTURE1),e.bindTexture(e.TEXTURE_2D,n),e.activeTexture(e.TEXTURE0),e.uniform1i(l.u_pictured,+!!t.map),t.map?s(t.map):e.bindTexture(e.TEXTURE_2D,c.blank),e.uniform1i(l.u_straight,+(t.blend===O)),t.blend===D?e.blendFuncSeparate(e.ONE,e.ONE,e.ONE,e.ONE):t.blend===O?e.blendFuncSeparate(e.DST_COLOR,e.ZERO,e.ONE,e.ONE):e.blendFunc(e.ONE,e.ONE_MINUS_SRC_ALPHA),e.uniform1f(l.u_frames,t.frames),e.uniform1f(l.u_blend,+!!t.blended),t.lines){let n=te(t);e.uniform1i(l.u_mode,2),e.uniform1f(l.u_facing,t.facing),e.bindVertexArray(c.ribbons),e.bindBuffer(e.ARRAY_BUFFER,c.corners),e.bufferData(e.ARRAY_BUFFER,n,e.DYNAMIC_DRAW),e.drawArrays(e.TRIANGLE_STRIP,0,n.length/w)}else e.uniform1i(l.u_mode,t.mode),e.bindVertexArray(c.squares),e.bindBuffer(e.ARRAY_BUFFER,c.rows),e.bufferData(e.ARRAY_BUFFER,t.far?$(t,Q(i,r)):t.rows,e.DYNAMIC_DRAW),e.drawArraysInstanced(e.TRIANGLE_STRIP,0,4,t.count)}};return a.at=i.slice(12,15),a}export{d as a,v as c,h as d,_ as f,re as i,b as l,ne as n,f as o,p,$ as r,m as s,Q as t,y as u};