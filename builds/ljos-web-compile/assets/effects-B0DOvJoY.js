import{Kt as e,Pt as t,V as n,st as r,ut as i}from"./object-CEhtTGMD.js";import{a,c as o,i as s,n as c,o as l,r as u,s as d,t as ee}from"./values-bxriiyF4.js";import{i as f}from"./mesh-CbcISGlR.js";import{b as te,y as ne}from"./scene-DasJWbRT.js";var re=new Set(`void bool int uint float vec2 vec3 vec4 ivec2 ivec3 ivec4 uvec2 uvec3 uvec4 bvec2 bvec3 bvec4 mat2 mat3 mat4 mat2x2 mat2x3 mat2x4 mat3x2 mat3x3 mat3x4 mat4x2 mat4x3 mat4x4 sampler2D sampler3D samplerCube sampler2DShadow samplerCubeShadow sampler2DArray sampler2DArrayShadow isampler2D isampler3D isamplerCube isampler2DArray usampler2D usampler3D usamplerCube usampler2DArray`.split(` `)),p=new Set(`const in out inout uniform highp mediump lowp flat smooth centroid invariant precise attribute varying layout`.split(` `)),ie=new Set(`struct precision if else for while do return break continue discard switch case default true false location main`.split(` `)),ae=new Set(`radians degrees sin cos tan asin acos atan sinh cosh tanh asinh acosh atanh pow exp log exp2 log2 sqrt inversesqrt abs sign floor trunc round roundEven ceil fract mod modf min max clamp mix step smoothstep isnan isinf floatBitsToInt floatBitsToUint intBitsToFloat uintBitsToFloat length distance dot cross normalize faceforward reflect refract matrixCompMult outerProduct transpose determinant inverse lessThan lessThanEqual greaterThan greaterThanEqual equal notEqual any all not textureSize texture textureProj textureLod textureOffset texelFetch texelFetchOffset textureProjOffset textureLodOffset textureProjLod textureProjLodOffset textureGrad textureGradOffset textureProjGrad textureProjGradOffset dFdx dFdy fwidth packSnorm2x16 unpackSnorm2x16 packUnorm2x16 unpackUnorm2x16 packHalf2x16 unpackHalf2x16`.split(` `)),m=[`float`,`vec2`,`vec3`,`vec4`],h=[`int`,`ivec2`,`ivec3`,`ivec4`],g=[`uint`,`uvec2`,`uvec3`,`uvec4`],_=[`bool`,`bvec2`,`bvec3`,`bvec4`],oe=[m,h,g,_],v=/^mat([234])(?:x([234]))?$/,y=e=>oe.find(t=>t.includes(e))??null,b=e=>(y(e)?.indexOf(e)??-1)+1,x=e=>m.includes(e)||v.test(e??``),S=e=>h.includes(e)||g.includes(e),C=/(\s+|\/\/[^\n]*|\/\*[\s\S]*?\*\/)|(#[^\n]*)|([A-Za-z_]\w*)|((?:0[xX][0-9a-fA-F]+|\d+\.?\d*(?:[eE][-+]?\d+)?|\.\d+(?:[eE][-+]?\d+)?)(?:[uUfF]|lf|LF)?)|(<<=|>>=|\+\+|--|<<|>>|<=|>=|==|!=|&&|\|\||\^\^|[-+*/%&|^]=|[\s\S])/y;function w(e){let t=[];C.lastIndex=0;for(let n;n=C.exec(e);){let e=n[1]===void 0?n[2]===void 0?n[3]===void 0?n[4]===void 0?`mark`:`number`:`name`:`line`:`space`;t.push({kind:e,text:n[0]})}return t}function se(e){let t=e.match(/\d+|\|\||&&|[<>=!]=|[-+*/%<>!()]/g)??[],n=0,r={"||":1,"&&":2,"==":3,"!=":3,"<":4,">":4,"<=":4,">=":4,"+":5,"-":5,"*":6,"/":6,"%":6},i={"||":(e,t)=>e||t?1:0,"&&":(e,t)=>e&&t?1:0,"==":(e,t)=>+(e===t),"!=":(e,t)=>e===t?0:1,"<":(e,t)=>+(e<t),">":(e,t)=>+(e>t),"<=":(e,t)=>+(e<=t),">=":(e,t)=>+(e>=t),"+":(e,t)=>e+t,"-":(e,t)=>e-t,"*":(e,t)=>e*t,"/":(e,t)=>t?Math.trunc(e/t):0,"%":(e,t)=>t?e%t:0},a=()=>{let e=t[n++];if(e===`!`)return+!a();if(e===`-`)return-a();if(e===`+`)return a();if(e===`(`){let e=o(1);return n++,e}return Number(e)||0},o=e=>{let s=a();for(;r[t[n]]>=e;){let e=t[n++];s=i[e](s,o(r[e]+1))}return s};return o(1)}function ce(e){let t=e.length-1;for(;t>=0&&e[t].kind===`space`;)t--;if(e[t]?.text!==`(`)return null;let n=[[]];for(let r=1,i=t-1;i>=0;i--){let{text:t}=e[i];if(t===`(`)r++;else if(t===`)`&&--r===0)return{parts:n,left:i};t===`,`&&r===1?n.push([]):n.at(-1).push(e[i])}return null}function le(e,t){return e.split(/\s*##\s*/).map(e=>w(e).map(e=>(e.kind===`name`?t.get(e.text):null)??e.text).join(``)).join(``)}function T(e,t){let n=``;for(;e.length;){let r=e.pop();if(r.kind===`line`){let e=/^#\s*(define|undef)\s+(\w+)(\(?)(.*)$/.exec(r.text.replace(/\/\/.*/,``));if(!e)n+=r.text;else if(e[1]===`undef`)t.delete(e[2]);else if(!e[3])t.set(e[2],{body:e[4].trim()});else{let n=e[4].indexOf(`)`),r=e[4].slice(0,n).split(`,`).map(e=>e.trim()).filter(Boolean);t.set(e[2],{params:r,body:e[4].slice(n+1).trim()})}continue}let i=r.kind===`name`&&!r.from?.has(r.text)?t.get(r.text):null;if(!i){n+=r.text;continue}let a=new Map;if(i.params){let o=ce(e),s=i.params.length===0&&o?.parts.length===1&&o.parts[0].every(e=>e.kind===`space`);if(!o||o.parts.length!==i.params.length&&!s){n+=r.text;continue}e.length=o.left,a=new Map(i.params.map((e,n)=>[e,T([...o.parts[n]].reverse(),t).trim()]))}let o=new Set(r.from).add(r.text);e.push(...w(` ${le(i.body,a)} `).map(e=>({...e,from:o})).reverse())}return n}function ue(e,t={}){let n=new Map(Object.entries(t).map(([e,t])=>[e,String(t)])),r=e=>{let t=e.replace(/\/\/.*|\/\*.*?\*\//g,``).replace(/defined\s*\(?\s*(\w+)\s*\)?/g,(e,t)=>n.has(t)?`1`:`0`);for(let e=0;e<8;e++)t=t.replace(/[A-Za-z_]\w*/g,e=>n.get(e)??`0`);return se(t)!==0},i=[],a=()=>i.every(e=>e.now),o=[],s=e.replace(/\/\/.*|\/\*[^]*?\*\//g,e=>e.startsWith(`//`)?e:e.replace(/[^\n]/g,``));for(let e of s.replace(/\\\r?\n/g,``).split(`
`)){let t=/^\s*#\s*(\w+)\s*(.*?)\s*$/.exec(e);if(!t){o.push(a()?e:``);continue}let[,s,c]=t,l=``;if(s===`if`||s===`ifdef`||s===`ifndef`){let e=a()&&(s===`if`?r(c):n.has(c.split(/\s/)[0])===(s===`ifdef`));i.push({now:e,any:e,above:a()})}else if(s===`elif`||s===`else`){let e=i[i.length-1];e&&(e.now=e.above&&!e.any&&(s===`else`||r(c)),e.any||=e.now)}else if(s===`endif`)i.pop();else if(!a())l=``;else if(s===`define`){let[,t,r,i]=/^(\w+)(\(?)\s*(.*)$/.exec(c)??[];t&&n.set(t,r?`0`:i.replace(/\/\/.*|\/\*.*?\*\//g,``).trim()),l=e.trim()}else s===`undef`&&(n.delete(c),l=e.trim());o.push(l)}let c=new Map(Object.entries(t).map(([e,t])=>[e,{body:String(t)}]));return T(w(o.join(`
`)).reverse(),c)}function E(e){let t=``;return w(e).map(e=>{let{kind:n,text:r}=e;if(n===`space`)return r;let i=n===`name`&&t!==`.`&&!re.has(r)&&!p.has(r)&&!ie.has(r)&&!ae.has(r)&&!r.startsWith(`gl_`);return t=r,i?`qt_${r}`:r}).join(``)}var de=e=>e.some(e=>!e.type)?null:e.reduce((e,t)=>b(t.type)>b(e)?t.type:e,null),D=e=>(t,n)=>{for(let e of n)t.fit(e,`float`);return e(n)},O=(e,t)=>{if(t.some(e=>x(e.type)))for(let n of t)e.fit(n,`float`);return de(t)},k=e=>e?/Shadow$/.test(e)?`float`:e.startsWith(`isampler`)?`ivec4`:e.startsWith(`usampler`)?`uvec4`:e.startsWith(`sampler`)?`vec4`:null:null,A=(e,t)=>{for(let n of t.slice(1))e.fit(n,`float`);return k(t[0]?.type)},fe=(e,t)=>(O(e,t),_[b(t[0]?.type)-1]??null),j={length:D(()=>`float`),distance:D(()=>`float`),dot:D(()=>`float`),determinant:()=>`float`,cross:D(()=>`vec3`),transpose:(e,t)=>t[0]?.type??null,inverse:(e,t)=>t[0]?.type??null,matrixCompMult:(e,t)=>t[0]?.type??null,not:(e,t)=>t[0]?.type??null,any:()=>`bool`,all:()=>`bool`,isnan:(e,t)=>_[b(t[0]?.type)-1]??null,isinf:(e,t)=>_[b(t[0]?.type)-1]??null,floatBitsToInt:(e,t)=>h[b(t[0]?.type)-1]??null,floatBitsToUint:(e,t)=>g[b(t[0]?.type)-1]??null,intBitsToFloat:(e,t)=>m[b(t[0]?.type)-1]??null,uintBitsToFloat:(e,t)=>m[b(t[0]?.type)-1]??null,texture:A,textureLod:A,textureProj:A,textureGrad:A,textureProjLod:A,textureOffset:(e,t)=>k(t[0]?.type),texelFetch:(e,t)=>k(t[0]?.type),texelFetchOffset:(e,t)=>k(t[0]?.type),textureSize:(e,t)=>/3D|Array/.test(t[0]?.type??``)?`ivec3`:`ivec2`};for(let e of`radians degrees sin cos tan asin acos atan sinh cosh tanh asinh acosh atanh pow exp log exp2 log2 sqrt inversesqrt floor trunc round roundEven ceil fract mod mix step smoothstep normalize faceforward reflect refract dFdx dFdy fwidth`.split(` `))j[e]=D(de);for(let e of[`abs`,`sign`,`min`,`max`,`clamp`])j[e]=O;for(let e of[`lessThan`,`lessThanEqual`,`greaterThan`,`greaterThanEqual`,`equal`,`notEqual`])j[e]=fe;var pe={gl_FragCoord:`vec4`,gl_Position:`vec4`,gl_PointSize:`float`,gl_FrontFacing:`bool`,gl_VertexID:`int`,gl_InstanceID:`int`,gl_FragDepth:`float`,gl_PointCoord:`vec2`},me={"||":1,"^^":2,"&&":3,"|":4,"^":5,"&":6,"==":7,"!=":7,"<":8,">":8,"<=":8,">=":8,"<<":9,">>":9,"+":10,"-":10,"*":11,"/":11,"%":11},he=new Set([`=`,`+=`,`-=`,`*=`,`/=`,`%=`,`<<=`,`>>=`,`&=`,`^=`,`|=`]),M={kind:`end`,text:``};function ge(e,t,n){if(!t||!n)return null;let[r,i]=[v.exec(t),v.exec(n)];return r&&i?t===n?t:null:r?b(n)>1&&e===`*`?`vec${r[2]??r[1]}`:t:i?b(t)>1&&e===`*`?`vec${i[1]}`:n:b(n)>b(t)?n:t}var N=class e{constructor(){this.scopes=[new Map(Object.entries(pe))],this.functions=new Map,this.structs=new Map}fork(){let t=new e;return t.scopes=[new Map(this.scopes[0])],t.functions=new Map([...this.functions].map(([e,t])=>[e,[...t]])),t.structs=new Map(this.structs),t}declare(e){this.read(e,!1)}fitted(e){return this.read(e,!0)}read(e,t){for(this.all=w(e),this.code=[],this.all.forEach((e,t)=>{e.kind!==`space`&&e.kind!==`line`&&this.code.push(t)}),this.at=0,this.fixing=t,this.before=[],this.after=[],this.moved=[],this.begun=[];this.at<this.code.length;){let e=this.at;try{this.outside()}catch{this.scopes.length=1,this.at=e,this.past()}}if(!t)return null;let n=new Set;for(let[e,t]of this.moved)for(let r=e;r<=t;r++)n.add(r);return{text:this.all.map((e,t)=>n.has(t)?``:this.shown(t)).join(``),begun:this.begun.map(({name:e,from:t,to:n})=>`${e} = ${this.text(t,n)};`)}}shown(e){return(this.before[e]??``)+this.all[e].text+(this.after[e]??``)}text(e,t){let n=``;for(let r=e;r<=t;r++)n+=this.shown(r);return n}past(){let e=0;for(;this.at<this.code.length;){let{text:t}=this.next();if(t===`{`)e++;else if(t===`}`&&--e<=0){this.take(`;`);return}else if(t===`;`&&e===0)return}}peek(e=0){return this.all[this.code[this.at+e]]??M}here(){return this.code[this.at]??this.all.length-1}next(){let e=this.peek();if(e===M)throw Error(`ended`);return this.at++,e}is(e){return this.peek().text===e}take(e){return this.is(e)?(this.at++,!0):!1}expect(e){let t=this.here();if(!this.take(e))throw Error(`no ${e}`);return t}closed(e,t){this.expect(e);for(let n=1;n>0;){let{text:r}=this.next();r===e?n++:r===t&&n--}return this.code[this.at-1]}typed(e){return re.has(e)||this.structs.has(e)}lookup(e){for(let t=this.scopes.length-1;t>=0;t--){let n=this.scopes[t].get(e);if(n!==void 0)return n}return null}fit(e,t){if(!this.fixing||!e?.type||!t||e.type===t)return;let n=e.type,r=null;if(S(n)&&x(t)?r=m[b(n)-1]:h.includes(n)&&g.includes(t)&&(r=g[b(n)-1]),r){if(e.written)for(let t of e.written){let e=this.all[t];e.text=r===`float`?`${e.text.replace(/[uU]$/,``)}.0`:`${e.text}u`}else this.before[e.from]=`${r}(${this.before[e.from]??``}`,this.after[e.to]=`${this.after[e.to]??``})`;e.type=r,e.written=null}}matched(e,t){x(e.type)&&S(t.type)?this.fit(t,e.type):S(e.type)&&x(t.type)?this.fit(e,t.type):g.includes(e.type)&&h.includes(t.type)?this.fit(t,e.type):h.includes(e.type)&&g.includes(t.type)&&this.fit(e,t.type)}qualifiers(){let e=new Set;for(;this.peek().kind===`name`&&p.has(this.peek().text);){let{text:t}=this.next();e.add(t),t===`layout`&&this.closed(`(`,`)`)}return e}kind(){let e;if(this.take(`struct`)){if(e=this.peek().kind===`name`&&!this.is(`{`)?this.next().text:``,this.is(`{`)){let t=new Map;for(this.next();!this.take(`}`);){this.qualifiers();let e=this.kind();do{let n=this.next().text;for(t.set(n,this.is(`[`)?`${e}[]`:e);this.is(`[`);)this.closed(`[`,`]`)}while(this.take(`,`));this.expect(`;`)}this.structs.set(e,t)}}else{let t=this.next();if(t.kind!==`name`)throw Error(`no type`);e=this.typed(t.text)?t.text:null}for(;this.is(`[`);)this.closed(`[`,`]`),e&&=`${e}[]`;return e}outside(){if(this.take(`;`))return;if(this.is(`precision`))return this.unsaid();let e=this.qualifiers();if(this.take(`;`))return;let t=this.kind();if(this.take(`;`))return;let n=this.next();if(n.kind!==`name`)throw Error(`no name`);if(this.is(`(`))return this.function(t,n.text);if(this.is(`{`))throw Error(`block`);this.variables(t,n.text,{outside:!e.has(`const`)&&!e.has(`uniform`)&&!e.has(`in`)&&!e.has(`out`)})}unsaid(){let e=this.here();for(;!this.take(`;`);)this.next();this.fixing&&this.moved.push([e,this.code[this.at-1]])}variables(e,t,{outside:n=!1}={}){for(;;){let r=e;for(;this.is(`[`);)this.closed(`[`,`]`),r=r&&!r.endsWith(`[]`)?`${r}[]`:r;if(this.scopes[this.scopes.length-1].set(t,r),this.is(`=`)){let e=this.here();if(this.next(),this.is(`{`))this.closed(`{`,`}`);else{let i=this.assignment();this.fit(i,r),n&&this.fixing&&(this.moved.push([e,i.to]),this.begun.push({name:t,from:i.from,to:i.to}))}}if(!this.take(`,`))break;t=this.next().text}this.expect(`;`)}function(e,t){this.expect(`(`);let n=[];for(this.scopes.push(new Map),this.is(`void`)&&this.peek(1).text===`)`&&this.next();!this.is(`)`);){let e=this.qualifiers(),t=this.kind();if(this.peek().kind===`name`){let e=this.next().text;for(;this.is(`[`);)this.closed(`[`,`]`),t&&=`${t}[]`;this.scopes[this.scopes.length-1].set(e,t)}if(n.push({type:t,way:e.has(`out`)?`out`:e.has(`inout`)?`inout`:`in`}),!this.take(`,`))break}this.expect(`)`);let r=this.functions.get(t)??[];this.functions.set(t,r),r.some(e=>e.takes.length===n.length&&e.takes.every((e,t)=>e.type===n[t].type))||r.push({returns:e,takes:n}),this.take(`;`)||(this.returns=e,this.block()),this.scopes.pop()}block(){for(this.expect(`{`),this.scopes.push(new Map);!this.take(`}`);)this.statement();this.scopes.pop()}statement(){let e=this.peek();if(e.text===`{`)return this.block();if(!this.take(`;`)){if(e.kind===`name`)switch(e.text){case`if`:this.next(),this.expect(`(`),this.expression(),this.expect(`)`),this.statement(),this.take(`else`)&&this.statement();return;case`for`:this.next(),this.expect(`(`),this.scopes.push(new Map),this.take(`;`)||this.plain(),this.is(`;`)||this.expression(),this.expect(`;`),this.is(`)`)||this.expression(),this.expect(`)`),this.statement(),this.scopes.pop();return;case`while`:case`switch`:this.next(),this.expect(`(`),this.expression(),this.expect(`)`),this.statement();return;case`do`:this.next(),this.statement(),this.expect(`while`),this.expect(`(`),this.expression(),this.expect(`)`),this.expect(`;`);return;case`return`:this.next(),this.is(`;`)||this.fit(this.expression(),this.returns),this.expect(`;`);return;case`break`:case`continue`:case`discard`:this.next(),this.expect(`;`);return;case`case`:this.next(),this.ternary(),this.expect(`:`);return;case`default`:this.next(),this.expect(`:`);return;case`precision`:return this.unsaid()}this.plain()}}plain(){let e=this.peek(),t=e.kind===`name`&&(p.has(e.text)||e.text===`struct`);if(!t&&e.kind===`name`&&this.typed(e.text)){let e=1;if(this.peek(e).text===`[`){for(;this.peek(e).text!==`]`&&this.peek(e)!==M;)e++;e++}t=this.peek(e).kind===`name`}if(!t){this.expression(),this.expect(`;`);return}this.qualifiers();let n=this.kind();this.take(`;`)||this.variables(n,this.next().text)}expression(){let e=this.assignment();for(;this.take(`,`);){let t=this.assignment();e={type:t.type,from:e.from,to:t.to}}return e}assignment(){let e=this.ternary(),t=this.peek();if(t.kind!==`mark`||!he.has(t.text))return e;this.next();let n=this.assignment();return(t.text===`=`||[`+=`,`-=`,`*=`,`/=`].includes(t.text)&&(x(e.type)||g.includes(e.type)))&&this.fit(n,e.type),{type:e.type,from:e.from,to:n.to}}ternary(){let e=this.binary(1);if(!this.take(`?`))return e;let t=this.expression();this.expect(`:`);let n=this.assignment();return this.matched(t,n),{type:t.type??n.type,from:e.from,to:n.to}}binary(e){let t=this.unary();for(;;){let n=this.peek(),r=n.kind===`mark`?me[n.text]:void 0;if(!r||r<e)return t;this.next();let i=this.binary(r+1),a;r<=3?a=`bool`:r===7||r===8?(this.matched(t,i),a=`bool`):r<10||n.text===`%`?a=b(i.type)>b(t.type)?i.type:t.type:(this.matched(t,i),a=ge(n.text,t.type,i.type)),t={type:a,from:t.from,to:i.to}}}unary(){let e=this.peek();if(e.kind===`mark`&&[`-`,`+`,`!`,`~`,`++`,`--`].includes(e.text)){let t=this.here();this.next();let n=this.unary();return{type:n.type,from:t,to:n.to,written:e.text===`-`||e.text===`+`?n.written:null}}let t=this.first();for(;;)if(this.is(`[`)){this.next(),this.expression();let e=this.expect(`]`),n=t.type,r=v.exec(n??``);t={type:n?n.endsWith(`[]`)?n.slice(0,-2):r?`vec${r[2]??r[1]}`:y(n)?.[0]??null:null,from:t.from,to:e}}else if(this.is(`.`)){this.next();let e=this.here(),n=this.next().text;if(this.is(`(`)){t={type:`int`,from:t.from,to:this.closed(`(`,`)`)};continue}let r=this.structs.get(t.type),i=y(t.type);t={type:r?r.get(n)??null:i&&/^[xyzwrgbastpq]{1,4}$/.test(n)?i[n.length-1]:null,from:t.from,to:e}}else if(this.is(`++`)||this.is(`--`))t={type:t.type,from:t.from,to:this.here()},this.next();else return t}handed(){this.expect(`(`);let e=[];if(this.is(`void`)&&this.peek(1).text===`)`&&this.next(),!this.is(`)`))do e.push(this.assignment());while(this.take(`,`));return{args:e,to:this.expect(`)`)}}first(){let e=this.here(),t=this.next();if(t.kind===`number`){let{text:n}=t,r=/^0[xX]/.test(n),i=!r&&/[.eEfF]/.test(n)?`float`:/[uU]$/.test(n)?`uint`:`int`;return{type:i,from:e,to:e,written:i===`int`&&!r?[e]:null}}if(t.text===`(`){let t=this.expression();return{type:t.type,from:e,to:this.expect(`)`),written:t.written}}if(t.kind!==`name`)throw Error(`unexpected ${t.text}`);if(t.text===`true`||t.text===`false`)return{type:`bool`,from:e,to:e};if(this.typed(t.text)){let n=this.is(`[`);n&&this.closed(`[`,`]`);let{args:r,to:i}=this.handed();if(n)for(let e of r)this.fit(e,t.text);return{type:n?`${t.text}[]`:t.text,from:e,to:i}}if(this.is(`(`)){let{args:n,to:r}=this.handed();return{type:this.called(t.text,n),from:e,to:r}}return{type:this.lookup(t.text),from:e,to:e}}called(e,t){let n=this.functions.get(e);if(!n)return j[e]?.(this,t)??null;let r=n.filter(e=>e.takes.length===t.length),i=r.find(e=>e.takes.every((e,n)=>!t[n].type||e.type===t[n].type))??r[0]??n[0];return i.takes.forEach((e,n)=>{t[n]&&e.way===`in`&&this.fit(t[n],e.type)}),i.returns}},P={MODELVIEWPROJECTION_MATRIX:`qt_u_all`,VIEWPROJECTION_MATRIX:`qt_u_seen`,MODEL_MATRIX:`qt_u_world`,VIEW_MATRIX:`qt_u_view`,NORMAL_MATRIX:`qt_u_facing`,PROJECTION_MATRIX:`qt_u_projection`,INVERSE_PROJECTION_MATRIX:`qt_u_unprojected`,CAMERA_POSITION:`qt_u_eye`,CAMERA_DIRECTION:`qt_u_looking`,CAMERA_PROPERTIES:`qt_u_clips`,FRAMEBUFFER_Y_UP:`1.0`,NDC_Y_UP:`1.0`,NEAR_CLIP_VALUE:`(-1.0)`,IBL_MAXMIPMAP:`qt_u_probing.y`,IBL_HORIZON:`qt_u_probing.z`,IBL_EXPOSE:`qt_u_probing.w`,IBL_TEXTURE:`qt_u_probe`,POSITION:`gl_Position`,FRAGCOLOR:`qt_fragColor`,POINT_SIZE:`gl_PointSize`,FRAGCOORD:`gl_FragCoord`,SCREEN_TEXTURE:`qt_u_screen`,SCREEN_MIP_TEXTURE:`qt_u_screen`,DEPTH_TEXTURE:`qt_u_depth`,AO_TEXTURE:`qt_u_white`,VAR_WORLD_NORMAL:`qt_v_normal`,VAR_WORLD_TANGENT:`qt_v_tangent`,VAR_WORLD_BINORMAL:`qt_v_binormal`,VAR_WORLD_POSITION:`qt_v_position`,VAR_COLOR:`qt_v_color`,INSTANCE_COLOR:`qt_inst_color`,INSTANCE_DATA:`qt_inst_data`,INSTANCE_INDEX:`gl_InstanceID`,VIEW_INDEX:`0`,MORPH_POSITION:`qt_morphPosition`,MORPH_NORMAL:`qt_morphNormal`,MORPH_TANGENT:`qt_morphTangent`,MORPH_BINORMAL:`qt_morphBinormal`,MORPH_WEIGHTS:`qt_u_morphBy`,QT_MORPH_MAX_COUNT:`qt_u_morphs`,INPUT:`qt_u_input`,INPUT_UV:`qt_v_input`,TEXTURE_UV:`qt_v_texture`,INPUT_SIZE:`qt_u_inputSize`,OUTPUT_SIZE:`qt_u_outputSize`,FRAME:`qt_u_frame`},F={MAIN:`qt_customMain`,DIRECTIONAL_LIGHT:`qt_directionalLightProcessor`,POINT_LIGHT:`qt_pointLightProcessor`,SPOT_LIGHT:`qt_spotLightProcessor`,AMBIENT_LIGHT:`qt_ambientLightProcessor`,SPECULAR_LIGHT:`qt_specularLightProcessor`,POST_PROCESS:`qt_customPostProcessor`,IBL_PROBE:`qt_iblProbeProcessor`},_e=`inout vec3 VERTEX, inout vec3 NORMAL, inout vec2 UV0, inout vec2 UV1, inout vec3 TANGENT, inout vec3 BINORMAL, inout ivec4 JOINTS, inout vec4 WEIGHTS, inout vec4 COLOR, inout mat4 INSTANCE_MODEL_MATRIX, inout mat4 INSTANCE_MODELVIEWPROJECTION_MATRIX`,ve={MAIN:`inout vec4 BASE_COLOR, inout vec3 EMISSIVE_COLOR, inout float METALNESS, inout float ROUGHNESS, inout float SPECULAR_AMOUNT, inout float FRESNEL_POWER, inout vec3 NORMAL, inout vec3 TANGENT, inout vec3 BINORMAL, in vec2 UV0, in vec2 UV1, in vec3 VIEW_VECTOR, inout float IOR, inout float OCCLUSION_AMOUNT, inout float CLEARCOAT_AMOUNT, inout float CLEARCOAT_FRESNEL_POWER, inout float CLEARCOAT_ROUGHNESS, inout vec3 CLEARCOAT_NORMAL, inout float CLEARCOAT_FRESNEL_SCALE, inout float CLEARCOAT_FRESNEL_BIAS, inout float FRESNEL_SCALE, inout float FRESNEL_BIAS, inout float TRANSMISSION_FACTOR, inout float THICKNESS_FACTOR, inout vec3 ATTENUATION_COLOR, inout float ATTENUATION_DISTANCE`,DIRECTIONAL_LIGHT:`inout vec3 DIFFUSE, in vec3 LIGHT_COLOR, in float SHADOW_CONTRIB, in vec3 TO_LIGHT_DIR, in vec3 NORMAL, in vec4 BASE_COLOR, in float METALNESS, in float ROUGHNESS, in vec3 VIEW_VECTOR`,POINT_LIGHT:`inout vec3 DIFFUSE, in vec3 LIGHT_COLOR, in float LIGHT_ATTENUATION, in float SHADOW_CONTRIB, in vec3 TO_LIGHT_DIR, in vec3 NORMAL, in vec4 BASE_COLOR, in float METALNESS, in float ROUGHNESS, in vec3 VIEW_VECTOR`,SPOT_LIGHT:`inout vec3 DIFFUSE, in vec3 LIGHT_COLOR, in float LIGHT_ATTENUATION, in float SPOT_FACTOR, in float SHADOW_CONTRIB, in vec3 TO_LIGHT_DIR, in vec3 NORMAL, in vec4 BASE_COLOR, in float METALNESS, in float ROUGHNESS, in vec3 VIEW_VECTOR`,AMBIENT_LIGHT:`inout vec3 DIFFUSE, in vec3 TOTAL_AMBIENT_COLOR, in vec3 NORMAL, in vec3 VIEW_VECTOR`,SPECULAR_LIGHT:`inout vec3 SPECULAR, in vec3 LIGHT_COLOR, in float LIGHT_ATTENUATION, in float SHADOW_CONTRIB, in vec3 FRESNEL_CONTRIB, in vec3 TO_LIGHT_DIR, in vec3 NORMAL, in vec4 BASE_COLOR, in float METALNESS, in float ROUGHNESS, in float SPECULAR_AMOUNT, in vec3 VIEW_VECTOR`,POST_PROCESS:`inout vec4 COLOR_SUM, in vec4 DIFFUSE, in vec3 SPECULAR, in vec3 EMISSIVE, in vec2 UV0, in vec2 UV1`,IBL_PROBE:`inout vec3 DIFFUSE, inout vec3 SPECULAR, in vec4 BASE_COLOR, in float AO_FACTOR, in float SPECULAR_AMOUNT, in float ROUGHNESS, in vec3 NORMAL, in vec3 VIEW_VECTOR, in mat3 IBL_ORIENTATION`};function I(e){return new Set(String(e??``).match(/\b[A-Z][A-Z0-9_]+\b/g))}function L(e,t,n){let r=w(ue(e,{QSHADER_VIEW_COUNT:1})),i=r.filter(e=>e.kind!==`space`&&e.kind!==`line`),a=new Set,o=[];return i.forEach((e,s)=>{let{text:c}=e;if(e.kind===`name`&&i[s-1]?.text!==`.`){if(c===`VARYING`){e.text=t?`out`:`in`;let n=s+1;for(;i[n]&&i[n].text!==`;`;)n++;o.push({name:i[n-1]?.text,said:r.slice(r.indexOf(e)+1,r.indexOf(i[n])).map(e=>e.text).join(``).trim()})}else if(F[c]&&i[s-1]?.text===`void`&&i[s+1]?.text===`(`){a.add(c),e.text=F[c];let t=s+2;for(;i[t]&&i[t].text!==`)`;)i[t++].text=``;i[s+1].text=`(${n(c)}`}else Object.hasOwn(P,c)&&(e.text=P[c])}}),{text:r.map(e=>e.text).join(``),has:a,handed:o}}var ye=[``,2,3,4],R=(e,t)=>ye.flatMap(n=>n?[[`${e}${n}`,`${e}${n}`],[`${e}${n}`,t]]:[[t,t]]),be=[...R(`vec`,`float`).map(([e,t])=>{let n=e===t?`y`:`${e}(y)`,r=e===`float`?e=>`${e[0]} < ${e[1]} ? y2 : x`:e=>`mix(x, y2, lessThan(${e[0]}, ${e[1]}))`;return`${e} qt_max(${e} x, ${t} y) { ${e} y2 = ${n}; return ${r([`x`,`y2`])}; }
${e} qt_min(${e} x, ${t} y) { ${e} y2 = ${n}; return ${r([`y2`,`x`])}; }`}),...[...R(`ivec`,`int`),...R(`uvec`,`uint`)].map(([e,t])=>`${e} qt_max(${e} x, ${t} y) { return max(x, y); }
${e} qt_min(${e} x, ${t} y) { return min(x, y); }`)].join(`
`),z=`
uniform mat4 u_view;
uniform mat4 u_projection;
uniform mat4 u_seen;
uniform mat4 u_unprojected;
uniform vec3 u_looking;
uniform vec2 u_clips;
uniform highp sampler2D u_screen;
uniform highp sampler2D u_depth;
uniform highp sampler2D u_white;
`,xe=`
layout(location = 13) in vec4 inst_data;
uniform vec3 u_eye;
uniform vec4 u_probing;
${z}
// What one target has for this corner, whatever it weighs: nothing, where
// the mesh has no such thing of its targets.
vec3 targeted(int first, int index) {
    return u_morphs > 0 && first >= 0 ? target(first + index) : vec3(0.0);
}
vec3 morphPosition(int index) { return targeted(u_morphAt.x, index); }
vec3 morphNormal(int index) { return targeted(u_morphAt.y, index); }
vec3 morphTangent(int index) { return targeted(u_morphAt.z, index); }
vec3 morphBinormal(int index) { return targeted(u_morphAt.w, index); }
`,Se=[`MORPH_POSITION`,`MORPH_NORMAL`,`MORPH_TANGENT`,`MORPH_BINORMAL`,`MORPH_WEIGHTS`],Ce=`
uniform mat4 u_all;
uniform mat4 u_world;
uniform mat3 u_facing;
uniform bool u_instanced;
${z}
vec3 sRGBToLinear(vec3 c) {
    return toLinear(c);
}

vec4 sRGBToLinear(vec4 c) {
    return vec4(toLinear(c.rgb), c.a);
}

vec3 linearTosRGB(vec3 c) {
    return toScreen(c);
}

vec4 linearTosRGB(vec4 c) {
    return vec4(toScreen(c.rgb), c.a);
}
`,we=(e,t,n)=>`
void main() {
    customGlobals();
    vec3 vertex = attr_pos;
    vec3 facing = attr_norm;
    vec2 uv0 = attr_uv0;
    vec2 uv1 = attr_uv1;
    vec3 tangent = attr_textan;
    vec3 binormal = attr_binormal;
    ivec4 joints = ivec4(attr_joints);
    vec4 weights = attr_weights;
    vec4 color = attr_color;
    mat4 world = u_world;
    mat3 turn = u_facing;
    mat4 all = u_all;
    if (u_instanced) {
        world = u_above * transpose(mat4(inst_row0, inst_row1, inst_row2, vec4(0.0, 0.0, 0.0, 1.0))) * u_world;
        turn = transpose(inverse(mat3(world)));
        all = u_all * world;
        color *= inst_color;
    }
    gl_PointSize = u_point;
    ${e.has(`MAIN`)?`customMain(vertex, facing, uv0, uv1, tangent, binormal, joints, weights, color, world, all);`:``}
    ${n===`all`?`if (u_morphs > 0) vertex = morphed(vertex, u_morphAt.x);`:``}
    ${n===`none`?``:`if (u_morphs > 0) { facing = morphed(facing, u_morphAt.y); tangent = morphed(tangent, u_morphAt.z); binormal = morphed(binormal, u_morphAt.w); }`}
    vec4 position = vec4(vertex, 1.0);
    if (u_skinned && weights != vec4(0.0)) {
        mat4 moved = bone(joints.x * 2) * weights.x + bone(joints.y * 2) * weights.y + bone(joints.z * 2) * weights.z + bone(joints.w * 2) * weights.w;
        position = moved * position;
        facing = (mat3(bone(joints.x * 2 + 1)) * weights.x + mat3(bone(joints.y * 2 + 1)) * weights.y + mat3(bone(joints.z * 2 + 1)) * weights.z + mat3(bone(joints.w * 2 + 1)) * weights.w) * facing;
        tangent = mat3(moved) * tangent;
        binormal = mat3(moved) * binormal;
    }
    v_color = color;
    v_position = (world * position).xyz;
    v_normal = normalize(turn * facing);
    v_tangent = mat3(world) * tangent;
    v_binormal = mat3(world) * binormal;
    v_uv = uv0;
    v_uv1 = uv1;
    ${t?``:`gl_Position = all * position;`}
}
`,Te=e=>`
void main() {
    customGlobals();
    fragColor = vec4(1.0);
    ${e.has(`MAIN`)?`customMain();`:``}
}
`,Ee=(e,t)=>`
void main() {
    customGlobals();
    vec4 custom = vec4(1.0);
    vec3 given = vec3(0.0);
    float metalness = 0.0;
    float roughness = 0.0;
    float specular = 0.5;
    float power = 5.0;
    float ior = 1.5;
    float reached = 1.0;
    float side = u_sided && !gl_FrontFacing ? -1.0 : 1.0;
    vec3 N = normalize(v_normal) * side;
    vec3 T = normalize(v_tangent) * side;
    vec3 B = normalize(v_binormal) * side;
    vec3 V = normalize(u_eye - v_position);
    float coat = 0.0;
    float coatPower = 5.0;
    float coatRoughness = 0.0;
    vec3 coated = N;
    vec2 coatEdge = vec2(1.0, 0.0);
    vec2 edged = vec2(1.0, 0.0);
    float through = 0.0;
    float thick = 0.0;
    vec3 dimming = vec3(1.0);
    float dimmingBy = 0.0;
    ${e.has(`MAIN`)?`customMain(custom, given, metalness, roughness, specular, power, N, T, B, v_uv, v_uv1, V, ior, reached, coat, coatPower, coatRoughness, coated, coatEdge.x, coatEdge.y, edged.x, edged.y, through, thick, dimming, dimmingBy);`:``}
    vec3 coating = vec3(0.0);
    vec4 base = custom * (u_colors ? v_color : vec4(1.0));
    float alpha = base.a * u_opacity;
    vec3 diffuse = vec3(0.0);
    vec3 shine = vec3(0.0);
    vec3 dim = u_ambient * (1.0 - metalness) * base.rgb;
    ${e.has(`AMBIENT_LIGHT`)?`ambientLightProcessor(diffuse, dim, N, V);`:`diffuse = dim;`}
    float bent = ((ior - 1.0) * (ior - 1.0)) / ((ior + 1.0) * (ior + 1.0));
    vec3 f0 = vec3(bent) * (1.0 - metalness) + base.rgb * metalness;
    float NdotV = clamp(dot(N, V), 0.0, 1.0);
    float edge = power == 0.0 ? 1.0 : pow(1.0 - NdotV, power);
    vec3 turning = f0 + (max(vec3(1.0 - roughness), f0) - f0) * edge;
    vec3 amount = vec3(metalness + specular * (1.0 - metalness)) * clamp(edged.y + edged.x * turning, 0.0, 1.0);
    for (int index = 0; index < u_count; index++) {
        vec3 L = -u_lightWay[index];
        float fade = 1.0;
        float kind = u_lightPlace[index].w;
        // Qt takes what is metal out of the light here, and out of the sum
        // of them once more below.
        vec3 less = u_lightColor[index] * (1.0 - metalness);
        if (kind < 0.5) {
            ${e.has(`DIRECTIONAL_LIGHT`)?`directionalLightProcessor(diffuse, less, 1.0, L, N, custom, metalness, roughness, V);`:`diffuse += base.rgb * less * burley(N, L, V, roughness);`}
        } else {
            vec3 to = u_lightPlace[index].xyz - v_position;
            float far = max(length(to), 0.000001);
            L = to / far;
            vec3 by = u_lightFade[index];
            fade = 1.0 / (by.x + by.y * far + by.z * far * far);
            if (kind < 1.5) {
                ${e.has(`POINT_LIGHT`)?`pointLightProcessor(diffuse, less, fade, 1.0, L, N, custom, metalness, roughness, V);`:`diffuse += base.rgb * less * fade * burley(N, L, V, roughness);`}
            } else {
                vec2 cone = u_lightCone[index];
                float spot = smoothstep(cone.x, max(cone.y, cone.x + 0.0001), dot(-L, u_lightWay[index]));
                if (spot > 0.0) {
                    ${e.has(`SPOT_LIGHT`)?`spotLightProcessor(diffuse, less, fade, spot, 1.0, L, N, custom, metalness, roughness, V);`:`diffuse += base.rgb * less * fade * spot * burley(N, L, V, roughness);`}
                }
                fade *= spot;
            }
        }
        ${e.has(`SPECULAR_LIGHT`)?`specularLightProcessor(shine, u_lightColor[index], fade, 1.0, amount, L, N, custom, metalness, roughness, specular, V);`:`shine += u_lightColor[index] * fade * ggx(N, L, V, f0, roughness);`}
        ${t?`coating += u_lightColor[index] * fade * ggx(coated, L, V, vec3(bent), coatRoughness);`:``}
    }
    diffuse *= reached;
    if (u_mirroring.x > 0.5) {
        diffuse += base.rgb * (1.0 - amount) * aroundHere(N);
        shine += mirroredHere(N, V, amount, roughness);
        ${t?`coating += mirroredHere(coated, V, vec3(bent), coatRoughness);`:``}
    } else if (u_probing.x > 0.5 && u_probing.w >= 0.005) {
        vec3 about = vec3(0.0);
        vec3 back = vec3(0.0);
        ${e.has(`IBL_PROBE`)?`iblProbeProcessor(about, back, custom, reached, specular, roughness, N, V, u_probeTurn);`:`about = base.rgb * (1.0 - amount) * around(N);
        back = mirrored(N, V, amount, roughness);`}
        diffuse += about * reached;
        shine += back * reached;
        ${t&&!e.has(`IBL_PROBE`)?`coating += mirrored(coated, V, vec3(bent), coatRoughness) * reached;`:``}
    }
    diffuse *= 1.0 - metalness;
    if (u_fogDepth.w + u_fogHeight.w > 0.5) fogged(given, shine, diffuse);
    vec4 sum = vec4(diffuse + shine + given, alpha);
    ${t?`float turn = clamp(pow(clamp(dot(coated, V), 0.0, 1.0), coatPower), 0.0, 1.0);
    vec3 over = vec3(bent) + (vec3(1.0) - vec3(bent)) * (1.0 - turn);
    over = clamp(vec3(coatEdge.y) + coatEdge.x * over, 0.0, 1.0);
    sum.rgb = sum.rgb * (1.0 - coat * over) + coating * coat;`:``}
    ${e.has(`POST_PROCESS`)?`customPostProcessor(sum, vec4(diffuse, alpha), shine, given, v_uv, v_uv1);`:``}
    fragColor = vec4(tonemap(sum.rgb), sum.a);
}
`,B=new Map;function V(e,t){let n=B.get(e);if(!n){let r=E(e.slice(0,e.lastIndexOf(`void main()`)).replace(`precision highp float;`,`precision highp float;
precision highp int;`)+t),i=new N;i.declare(r),B.set(e,n={text:r,reader:i})}return n}function H(e,t){let n=w(e),r=0,i=0,a=!1;return n.map(({kind:e,text:o},s)=>{if(o===`{`?t++:o===`}`?t--:o===`(`?r++:o===`)`?r--:o===`[`?i++:o===`]`?i--:o===`const`&&r===0?a=!0:o===`;`&&(a=!1),e!==`name`||o!==`max`&&o!==`min`||t===0||i>0||a)return o;let c=e=>{let t=s+e;for(;n[t]?.kind===`space`||n[t]?.kind===`line`;)t+=e;return n[t]?.text};return c(1)===`(`&&c(-1)!==`.`?`qt_${o}`:o}).join(``)}function U({text:e,reader:t},n,r,i,a){let o=t.fork();o.declare(`${n}\n${r}`);let s=o.fitted(i);return`${e}\n${n}\n${r}\n${be}\n${H(s.text,0)}\nvoid qt_customGlobals() {\n${H(s.begun.join(`
`),1)}\n}\n${E(a)}`}function De(e,{vertex:t,fragment:n,shaded:r,declared:i}){let a=L(t,!0,()=>_e),o=L(n,!1,e=>r?ve[e]:``),s=o.handed.filter(e=>!a.handed.some(t=>t.name===e.name)).map(e=>`out ${e.said};`),c=I(t),l=String(t??``).trim()?a.has.has(`MAIN`)&&Se.some(e=>c.has(e))?`none`:`facing`:`all`;return{vertex:U(V(e.vertex,xe),i,s.join(`
`),a.text,we(a.has,c.has(`POSITION`),l)),fragment:U(V(e.fragment,Ce),i,``,o.text,r?Ee(o.has,I(n).has(`CLEARCOAT_AMOUNT`)):Te(o.has))}}var W=`
uniform highp sampler2D u_input;
uniform highp sampler2D u_depth;
uniform vec2 u_inputSize;
uniform vec2 u_outputSize;
uniform float u_frame;
uniform vec2 u_clips;
uniform mat4 u_projection;
uniform mat4 u_unprojected;
`,G=e=>{let t=new N,n=E(e);return t.declare(n),{text:n,reader:t}},Oe=null,ke=()=>Oe??={vertex:G(`#version 300 es
precision highp float;
precision highp int;
layout(location = 0) in vec3 attr_pos;
layout(location = 1) in vec2 attr_uv;
out vec2 v_input;
out vec2 v_texture;
${W}`),fragment:G(`#version 300 es
precision highp float;
precision highp int;
in vec2 v_input;
in vec2 v_texture;
layout(location = 0) out vec4 fragColor;
${W}`)};function Ae({vertex:e,fragment:t,declared:n}){let r=L(e,!0,()=>`inout vec3 VERTEX`),i=L(t,!1,()=>``),a=i.handed.filter(e=>!r.handed.some(t=>t.name===e.name)).map(e=>`out ${e.said};`),o=ke();return{vertex:U(o.vertex,n,a.join(`
`),r.text,`
void main() {
    customGlobals();
    vec3 vertex = attr_pos;
    v_input = attr_uv;
    v_texture = attr_uv;
    ${r.has.has(`MAIN`)?`customMain(vertex);`:``}
    gl_Position = vec4(vertex, 1.0);
}
`),fragment:U(o.fragment,n,``,i.text,`
void main() {
    customGlobals();
    fragColor = texture(u_input, v_input);
    ${i.has.has(`MAIN`)?`customMain();`:``}
}
`)}}var K=n(`TextureInput`,f,{properties:{texture:null,enabled:!0}}),je=new TextDecoder,q=new Set;function J(e,t){let n=String(e??``);if(!n)return``;let r=i(n),a=ne(r,`text`,e=>je.decode(e)).state();return a?.error?(q.has(r)||console.warn(`${t.$type.typeName}: ${r}: ${a.error}`),q.add(r),``):a}function Y(t,n){if(t===r.bool||typeof n==`boolean`)return{type:`bool`,value:+!!n};if(t===r.int)return{type:`int`,value:Number(n)|0};if(t===r.real||typeof n==`number`)return{type:`float`,value:Number(n)||0};if(t===r.color||n instanceof e)return{type:`vec4`,value:te(n)};if(n instanceof l)return{type:`vec2`,value:[n.x,n.y]};if(n instanceof d)return{type:`vec3`,value:[n.x,n.y,n.z]};if(n instanceof o)return{type:`vec4`,value:[n.x,n.y,n.z,n.w]};if(n instanceof u)return{type:`vec4`,value:[n.x,n.y,n.z,n.scalar]};if(n instanceof s)return{type:`vec4`,value:[n.x,n.y,n.width,n.height]};if(n instanceof a)return{type:`vec2`,value:[n.width,n.height]};if(n instanceof c)return{type:`vec2`,value:[n.x,n.y]};if(n instanceof ee){let e=n;return{type:`mat4`,value:[e.m11,e.m21,e.m31,e.m41,e.m12,e.m22,e.m32,e.m42,e.m13,e.m23,e.m33,e.m43,e.m14,e.m24,e.m34,e.m44]}}return n?.$type?.chain.includes(K)?{type:`sampler2D`,value:n}:null}var Me=new WeakMap;function Ne(e,t){let n=Me.get(e.$type);if(!n){let{chain:r}=e.$type;n=[...new Set(r.slice(r.indexOf(t)+1).flatMap(e=>Object.keys(e.spec.properties??{})))],Me.set(e.$type,n)}return n}function Pe(e,n){let r=[],i=!1;for(let a of Ne(e,n)){let n=e[a],o=Y(t(e,a)?.kind,n);if(o){if(o.type===`sampler2D`){let e=n.enabled?n.texture:null;o.value=e?.$texture?.()??null,e&&(e.sourceItem||e.textureData||String(e.source??``))&&!o.value&&(i=!0)}r.push({name:a,...o})}}return{uniforms:r,waiting:i}}var Fe=e=>e.map(({name:e,type:t})=>`uniform ${t===`sampler2D`?`highp sampler2D`:t} ${e};`).join(`
`),Ie={Unknown:0,RGBA8:1,RGBA16F:2,RGBA32F:3,R8:4,R16:5,R16F:6,R32F:7},Le=1,Re=2,ze=1,Be=n(`Buffer`,f,{properties:{format:Ie.RGBA8,textureFilterOperation:Re,textureCoordOperation:ze,sizeMultiplier:1,bufferFlags:0,name:``},enums:{...Ie,Nearest:Le,Linear:Re,ClampToEdge:ze,MirroredRepeat:2,Repeat:3,None:0,SceneLifetime:1},setup(e){e.$buffer=()=>({name:String(e.name??``),format:e.format,filter:e.textureFilterOperation,wrap:e.textureCoordOperation,scale:Number(e.sizeMultiplier)||0})}}),X=n(`Command`,f,{}),Ve=n(`BufferInput`,X,{properties:{buffer:null,sampler:``}}),He=n(`SetUniformValue`,X,{properties:{target:``,value:void 0}}),Ue=0,We=1,Ge=n(`Shader`,f,{properties:{shader:``,stage:We},enums:{Vertex:Ue,Fragment:We}}),Ke=n(`Pass`,f,{properties:{commands:void 0,output:null,shaders:void 0}}),Z=e=>e==null?[]:Array.isArray(e)?e:[e],Q=(e,t)=>!!e?.$type?.chain.includes(t),qe=new Map;function Je(e,t,n,r){let i=[e,n,r].join(`\0`),a=qe.get(i);return a||(a={vertex:n,fragment:r,declared:e,samplers:t,depth:I(`${n}\n${r}`).has(`DEPTH_TEXTURE`)},qe.set(i,a)),a}var $=n(`Effect`,f,{properties:{passes:void 0},setup(e){e.$passes=()=>{let{uniforms:n,waiting:r}=Pe(e,$),i=Fe(n),a=n.filter(({type:e})=>e===`sampler2D`).map(({name:e})=>e),o=r;return{uniforms:n,passes:Z(e.passes).filter(e=>Q(e,Ke)).map(r=>{let s=[``,``];for(let t of Z(r.shaders)){if(!Q(t,Ge))continue;let n=J(t.shader,e);n===null?o=!0:s[t.stage===Ue?0:1]=n}let c=[],l=[],u=e=>{let t=e?.$buffer?.();return t?.name?t:null};for(let i of Z(r.commands))if(Q(i,Ve))c.push({buffer:u(i.buffer),sampler:String(i.sampler??``)});else if(Q(i,He)){let r=String(i.target??``),a=n.find(e=>e.name===r),o=a&&Y(t(e,r)?.kind,i.value);o&&o.type===a.type&&o.type!==`sampler2D`&&l.push({name:r,...o})}let d=u(r.output);return{source:Je(i,a,...s),reads:c,set:l,output:d,format:d?0:r.output?.$buffer?.().format??0}}),waiting:o}}}});export{Ke as a,K as c,J as d,De as f,$ as i,Fe as l,I as m,Ve as n,He as o,Ae as p,X as r,Ge as s,Be as t,Pe as u};