import{H as e,V as t,it as n}from"./object-u7MQvBaw.js";import{t as r}from"./CustomMaterial-CTMiaqz9.js";import{c as i}from"./effects-CmA54P46.js";import{f as a,i as o,r as s}from"./mesh-DrvONJYo.js";import{c,l}from"./scene-DDNKPMQs.js";import{n as u,r as d,t as f}from"./paint-DcRcO-A8.js";var p=0,m=1,h=2,g=20,_=`VARYING vec4 tint;
VARYING vec2 place;
VARYING vec2 look;
VARYING float row;
`,v=`${_}
void MAIN()
{
    tint = INSTANCE_COLOR;
    place = UV0;
    look = INSTANCE_DATA.yz;
    row = fract(sin(float(INSTANCE_INDEX) * 12.9898) * 43758.5453);
    vec3 centre = INSTANCE_MODEL_MATRIX[3].xyz;
    float size = INSTANCE_DATA.x;
    // How a sprite is turned is its own: what the system's scale and turn did
    // to the row is taken out again, as a sprite is as big as it is told
    // wherever its system is.
    mat3 own = inverse(mat3(MODEL_MATRIX)) * mat3(INSTANCE_MODEL_MATRIX);
    if (billboard) {
        // Before the eye it is turned the other way round, as Qt has it.
        vec4 seen = VIEW_MATRIX * vec4(centre, 1.0);
        seen.xyz += transpose(own) * (VERTEX / 100.0 * size);
        POSITION = PROJECTION_MATRIX * seen;
    } else {
        POSITION = VIEWPROJECTION_MATRIX * vec4(centre + own * (VERTEX / 100.0 * size), 1.0);
    }
}
`,y=4095,b=`${_}
void MAIN()
{
    float along = VERTEX.x / 100.0 + 0.5;
    float ends = floor(INSTANCE_COLOR.a);
    tint = vec4(INSTANCE_COLOR.rgb, mix(ends / ${y}.0, INSTANCE_COLOR.a - ends, along));
    float side = VERTEX.y / 100.0;
    place = vec2(mix(INSTANCE_DATA.z, INSTANCE_DATA.w, along), UV0.y);
    look = vec2(0.0);
    row = 0.0;
    vec3 middle = INSTANCE_MODEL_MATRIX[3].xyz;
    vec3 way = INSTANCE_MODEL_MATRIX[0].xyz * VERTEX.x;
    float width = mix(INSTANCE_DATA.x, INSTANCE_DATA.y, along);
    vec3 across = mix(INSTANCE_MODEL_MATRIX[1].xyz, INSTANCE_MODEL_MATRIX[2].xyz, along);
    if (billboard) {
        vec4 seen = VIEW_MATRIX * vec4(middle + way, 1.0);
        vec2 aside = (mat3(VIEW_MATRIX) * across).xy;
        float wide = length(aside);
        if (wide > 0.0) {
            seen.xy += aside / wide * side * width;
        }
        POSITION = PROJECTION_MATRIX * seen;
    } else {
        POSITION = VIEWPROJECTION_MATRIX * vec4(middle + way + across * side * width, 1.0);
    }
}
`,x=`${_}
vec3 toLinear(vec3 c)
{
    return c * (c * (c * 0.305306011 + 0.682171111) + 0.012522878);
}

vec3 toScreen(vec3 c)
{
    vec3 s1 = sqrt(c);
    vec3 s2 = sqrt(s1);
    vec3 s3 = sqrt(s2);
    return 0.585122381 * s1 + 0.783140355 * s2 - 0.368262736 * s3;
}

vec3 filmic(vec3 c)
{
    return ((c * (0.15 * c + 0.05) + 0.004) / (c * (0.15 * c + 0.5) + 0.06)) - 0.02 / 0.3;
}

vec3 toned(vec3 c)
{
    if (tonemapping == 1.0) {
        return toScreen(c);
    }
    if (tonemapping == 2.0) {
        return toScreen(clamp((c * (2.51 * c + 0.03)) / (c * (2.43 * c + 0.59) + 0.14), 0.0, 1.0));
    }
    if (tonemapping == 3.0) {
        vec3 less = max(vec3(0.0), c - 0.004);
        return (less * (6.2 * less + 0.5)) / (less * (6.2 * less + 1.7) + 0.06);
    }
    if (tonemapping == 4.0) {
        return toScreen(filmic(c * 2.0) / filmic(vec3(11.2)));
    }
    return c;
}

vec4 pictured_at(float frame)
{
    float across = clamp(frame / frames, 0.0, 1.0) + (lined ? place.x : fract(place.x)) / frames;
    vec4 texel = texture(spritePicture, vec2(across, place.y));
    return vec4(toLinear(texel.rgb), texel.a);
}

void MAIN()
{
    vec4 color = tint;
    // Both are read whether they are used or not: a shader may not sample in
    // a branch that differs from one fragment to another.
    ivec2 size = textureSize(spriteTable, 0);
    // A table's first row is the last of its picture, as Qt has it.
    vec2 inTable = vec2(fract(look.x), 1.0 - row) * vec2(size);
    vec4 tabledColor = texelFetch(spriteTable, min(ivec2(inTable), size - ivec2(1)), 0);
    float frame = (frames - interpolate) * look.y;
    float between = fract(frame);
    vec4 first = pictured_at(frame - between);
    vec4 second = pictured_at(frame - between + 1.0);
    if (tabled) {
        color *= vec4(toLinear(tabledColor.rgb), tabledColor.a);
    }
    if (pictured) {
        color *= mix(first, second, between * interpolate);
    }
    float alpha = color.a * wholeOpacity;
    // Multiplying goes by the colour however much of it there is.
    FRAGCOLOR = vec4(toned(color.rgb) * (multiply ? 1.0 : alpha), alpha);
}
`;function S(e,t,n,r){let[i,a,o]=[n[r],n[r+1],n[r+2]],[s,c,l,u]=[n[r+3],n[r+4],n[r+5],n[r+6]];e[t]=1-2*(l*l+u*u),e[t+1]=2*(c*l-s*u),e[t+2]=2*(c*u+s*l),e[t+3]=i,e[t+4]=2*(c*l+s*u),e[t+5]=1-2*(c*c+u*u),e[t+6]=2*(l*u-s*c),e[t+7]=a,e[t+8]=2*(c*u-s*l),e[t+9]=2*(l*u+s*c),e[t+10]=1-2*(c*c+l*l),e[t+11]=o;for(let i=0;i<4;i++)e[t+12+i]=n[r+7+i];e[t+16]=n[r+11],e[t+17]=n[r+12],e[t+18]=n[r+14]}function C(e,t,n){let r=new Float32Array(e.count*g),i=e.far&&n?d(e,f(t.$world(),a(n))):e.rows;for(let t=0;t<e.count;t++)S(r,t*g,i,t*15);return r}function w(e){let t=new Float32Array(e.lines.reduce((e,{points:t})=>e+Math.max(0,t.length-1),0)*g),n=0;for(let{points:r}of e.lines){let i=1,a=1;for(let o=0;o+1<r.length;o++){let[s,c]=[r[o],r[o+1]];if(!s.binormal.some(Boolean)||!c.binormal.some(Boolean)){i*=e.grow,a*=e.fade,n+=g;continue}for(let e=0;e<3;e++)t[n+e*4]=(c.position[e]-s.position[e])/100,t[n+e*4+1]=s.binormal[e],t[n+e*4+2]=c.binormal[e],t[n+e*4+3]=(s.position[e]+c.position[e])/2;let l=a*e.fade;for(let e=0;e<3;e++)t[n+12+e]=(s.color[e]+c.color[e])/2;t[n+15]=Math.round(s.color[3]*a*y)+Math.min(.999,c.color[3]*l),t[n+16]=s.size*i,t[n+17]=c.size*i*e.grow,t[n+18]=s.length*e.stretch,t[n+19]=c.length*e.stretch,i*=e.grow,a=l,n+=g}}return t}var T=new Float32Array,E=t(`Instancing`,o,{setup(e){e.$table=()=>{let{kind:t,system:n,eye:r}=e.$of,i=u(t,n),a=i?i.lines?w(i):C(i,n,r()):T;return{data:a,count:a.length/g,sheer:!0,sorted:!1,fresh:!0}}}}),D=t(`TextureInput`,i,{properties:{texture:e(e=>e.$named?.()??null)}}),O=t(`SpriteMaterial`,r,{properties:{spritePicture:null,spriteTable:null,pictured:e(e=>!!e.$kind.sprite),tabled:e(e=>!!e.$kind.colorTable),frames:e(e=>e.$kind.sprite&&e.$kind.spriteSequence?Math.max(1,Math.floor(e.$kind.spriteSequence.frameCount)):1),interpolate:e(e=>e.$kind.sprite&&e.$kind.spriteSequence?.interpolate?1:0),billboard:e(e=>!!e.$kind.billboard),multiply:e(e=>e.$kind.blendMode===h),lined:e(e=>!!e.$kind.$line),tonemapping:e(e=>e.$toned()),wholeOpacity:e(e=>{let t=1;for(let n=e.$system;n?.$type?.chain.includes(s);n=n.parent)t*=n.opacity;return t})}});function k(e,t){e.sourceAlphaBlend=r.One,e.destinationAlphaBlend=t===p?r.OneMinusSrcAlpha:r.One,e.sourceBlend=t===h?r.DstColor:r.One,e.destinationBlend=t===m?r.One:t===h?r.Zero:r.OneMinusSrcAlpha}function A(e,t,i,a){return n(null,()=>{let n=e=>{let t=D({});return t.$named=e,t},o=O({});o.$kind=e,o.$system=t,o.$toned=i,o.spritePicture=n(()=>e.sprite),o.spriteTable=n(()=>e.colorTable),o.shadingMode=r.Unshaded,o.depthDrawMode=c.NeverDepthDraw,o.cullMode=c.NoCulling,k(o,e.blendMode),o.__vertexShaderCode=e.$line?b:v,o.__fragmentShaderCode=x;let s=E({});s.$of={kind:e,system:t,eye:a};let u=l({});return u.source=`#Rectangle`,u.castsShadows=!1,u.receivesShadows=!1,u.pickable=!1,u.materials=o,u.instancing=s,{model:u,material:o,blend:e.blendMode}})}var j=new WeakMap;function M(e,t,n,r){let i=[];for(let a of e.$members().particles){if(!a.$sprite)continue;let o=j.get(a);o||j.set(a,o=new WeakMap);let s=o.get(t);s?s.blend!==a.blendMode&&(k(s.material,a.blendMode),s.blend=a.blendMode):o.set(t,s=A(a,e,n,r)),i.push(s.model)}return i}export{M as drawnModels};