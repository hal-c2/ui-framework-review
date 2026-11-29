// Compiles a dart2wasm-generated main module from `source` which can then
// be instantiated via the `instantiate` method.
//
// `source` needs to be a `Response` object (or promise thereof) e.g. created
// via the `fetch()` JS API.
export async function compileStreaming(source) {
  const builtins = {builtins: ['js-string'], importedStringConstants: ''};
  return new CompiledApp(
      await _compileStreaming(source, builtins), builtins);
}

// Compiles a dart2wasm-generated wasm module from `bytes` which is then
// instantiable via the `instantiate` method.
export async function compile(bytes) {
  const builtins = {builtins: ['js-string'], importedStringConstants: ''};
  return new CompiledApp(await WebAssembly.compile(bytes, builtins), builtins);
}

let _isCompileStreamingSupported;
async function _compileStreaming(source, builtins) {
  _isCompileStreamingSupported ??= WebAssembly.compileStreaming(
    new Response(
      new Uint8Array([0,97,115,109,1,0,0,0,1,4,1,96,0,0,2,23,1,14,119,97,115,109,58,106,115,45,115,116,114,105,110,103,4,99,97,115,116,0,0]),
      {headers: {'Content-Type': 'application/wasm'}},
    ),
    builtins,
  ).then(() => false, (e) => e instanceof WebAssembly.CompileError);
  if (await _isCompileStreamingSupported) {
    return WebAssembly.compileStreaming(source, builtins);
  }
  return WebAssembly.compile(await (await source).arrayBuffer(), builtins);
}

class CompiledApp {
  constructor(module, builtins) {
    this.module = module;
    this.builtins = builtins;
  }

  // The second argument is an options object containing:
  // `loadDeferredModules` is a JS function that takes an array of module names
  //   matching wasm files produced by the dart2wasm compiler. It also takes a
  //   callback that should be invoked for each loaded module with 2 arguments:
  //   (1) the module name, (2) the loaded module in a format supported by
  //   `WebAssembly.compile` or `WebAssembly.compileStreaming`. The callback
  //   returns a Promise that resolves when the module is instantiated.
  //   loadDeferredModules should return a Promise that resolves when all the
  //   modules have been loaded and the callback promises have resolved.
  // `loadDeferredId` is a JS function that takes load ID produced by the
  //   compiler when the `use-load-ids` option is passed. Each load ID maps to
  //   one or more wasm files as specified in the emitted JSON file. It also
  //   takes a callback that should be invoked for each loaded module with 2
  //   arguments: (1) the module name, (2) the loaded module in a format
  //   supported by `WebAssembly.compile` or `WebAssembly.compileStreaming`.
  //   The callback returns a Promise that resolves when the module is
  //   instantiated.
  //   loadDeferredId should return a Promise that resolves when all the
  //   modules have been loaded and the callback promises have resolved.
  async instantiate(additionalImports, {loadDeferredModules, loadDeferredId} = {}) {
    let dartInstance;

    // Prints to the console
    function printToConsole(value) {
      if (typeof dartPrint == "function") {
        dartPrint(value);
        return;
      }
      if (typeof console == "object" && typeof console.log != "undefined") {
        console.log(value);
        return;
      }
      if (typeof print == "function") {
        print(value);
        return;
      }

      throw "Unable to print message: " + value;
    }

    // A special symbol attached to functions that wrap Dart functions.
    const jsWrappedDartFunctionSymbol = Symbol("JSWrappedDartFunction");

    function finalizeWrapper(dartFunction, wrapped) {
      wrapped.dartFunction = dartFunction;
      wrapped[jsWrappedDartFunctionSymbol] = true;
      return wrapped;
    }

    // Imports
    const dart2wasm = {
            AB: (decoder, codeUnits) => decoder.decode(codeUnits),
      AC: o => o.byteOffset,
      AD: o => o.length,
      AE: (x0,x1) => x0.removeProperty(x1),
      AF: (x0,x1) => { x0.tabIndex = x1 },
      AG: (wasmFunction,f) => finalizeWrapper(f, function(x0,x1) { return wasmFunction(f,arguments.length,x0,x1) }),
      AH: x0 => x0.width,
      AI: x0 => x0.done,
      AJ: x0 => new Blob(x0),
      AK: x0 => x0.fontManifest,
      B: s => printToConsole(s),
      BB: (o, start, length) => new Uint8Array(o.buffer, o.byteOffset + start, length),
      BC: o => o.buffer,
      BD: o => {
        if (o === undefined) return 1;
        var type = typeof o;
        if (type === 'boolean') return 2;
        if (type === 'number') return 3;
        if (type === 'string') return 4;
        if (o instanceof Array) return 5;
        if (ArrayBuffer.isView(o)) {
          if (o instanceof Int8Array) return 6;
          if (o instanceof Uint8Array) return 7;
          if (o instanceof Uint8ClampedArray) return 8;
          if (o instanceof Int16Array) return 9;
          if (o instanceof Uint16Array) return 10;
          if (o instanceof Int32Array) return 11;
          if (o instanceof Uint32Array) return 12;
          if (o instanceof Float32Array) return 13;
          if (o instanceof Float64Array) return 14;
          if (o instanceof DataView) return 15;
        }
        if (o instanceof ArrayBuffer) return 16;
        // Feature check for `SharedArrayBuffer` before doing a type-check.
        if (globalThis.SharedArrayBuffer !== undefined &&
            o instanceof SharedArrayBuffer) {
            return 17;
        }
        if (o instanceof Promise) return 18;
        return 19;
      },
      BE: (x0,x1) => x0.appendChild(x1),
      BF: (x0,x1) => { x0.action = x1 },
      BG: x0 => new ResizeObserver(x0),
      BH: x0 => x0.clientHeight,
      BI: (o, m, a) => o[m].apply(o, a),
      BJ: x0 => x0.close(),
      BK: x0 => x0.assetManifest,
      C: Function.prototype.call.bind(Number.prototype.toString),
      CB: () => new TextDecoder("utf-8", {fatal: true}),
      CC: (b, o) => new DataView(b, o),
      CD: x0 => x0.state,
      CE: x0 => x0.debugShowSemanticsNodes,
      CF: (x0,x1) => { x0.method = x1 },
      CG: x0 => globalThis.parseFloat(x0),
      CH: x0 => x0.clientWidth,
      CI: x0 => x0.iterator,
      CJ: x0 => x0.naturalHeight,
      CK: x0 => x0.buildConfig,
      D: Function.prototype.call.bind(BigInt.prototype.toString),
      DB: () => new TextDecoder("utf-8", {fatal: false}),
      DC: (b, o, l) => new DataView(b, o, l),
      DD: x0 => x0.hash,
      DE: (o, c) => o instanceof c,
      DF: (x0,x1) => { x0.noValidate = x1 },
      DG: (x0,x1) => x0.getComputedStyle(x1),
      DH: x0 => x0.innerWidth,
      DI: () => globalThis.Symbol,
      DJ: x0 => x0.naturalWidth,
      DK: x0 => x0.length,
      E: (exn) => {
        let stackString = exn.toString();
        let frames = stackString.split('\n');
        let drop = 4;
        if (frames[0].startsWith('Error')) {
            drop += 1;
        }
        return frames.slice(drop).join('\n');
      },
      EB: s => s.trimLeft(),
      EC: Function.prototype.call.bind(DataView.prototype.getUint8),
      ED: (x0,x1,x2) => x0.removeEventListener(x1,x2),
      EE: x0 => x0.vendor,
      EF: x0 => x0.isConnected,
      EG: x0 => x0.documentElement,
      EH: (x0,x1) => x0.removeChild(x1),
      EI: (x0,x1) => new Intl.Segmenter(x0,x1),
      EJ: (x0,x1) => { x0.src = x1 },
      EK: x0 => x0.getReader(),
      F: () => new Error().stack,
      FB: (a, i, v) => a[i] = v,
      FC: Function.prototype.call.bind(DataView.prototype.setUint8),
      FD: (wasmFunction,f) => finalizeWrapper(f, function(x0) { return wasmFunction(f,arguments.length,x0) }),
      FE: (x0,x1) => x0.createTextNode(x1),
      FF: x0 => x0.click(),
      FG: x0 => x0.computedStyleMap(),
      FH: x0 => x0.firstChild,
      FI: x0 => x0.Segmenter,
      FJ: x0 => x0.displayHeight,
      FK: x0 => x0.value,
      G: s => JSON.stringify(s),
      GB: (l, r) => l === r,
      GC: Function.prototype.call.bind(DataView.prototype.getFloat64),
      GD: x0 => x0.state,
      GE: (x0,x1) => { x0.nonce = x1 },
      GF: (x0,x1) => x0.getElementsByClassName(x1),
      GG: (x0,x1) => x0.get(x1),
      GH: x0 => x0.viewConstraints,
      GI: () => new TextDecoder(),
      GJ: x0 => x0.displayWidth,
      GK: x0 => x0.done,
      H: Function.prototype.call.bind(Number.prototype.toString),
      HB: (x0,x1) => x0[x1],
      HC: o => {
        if (o === null || o === undefined) return 0;
        if (o instanceof Float64Array) return 1;
        return 2;
      },
      HD: (x0,x1,x2) => x0.addEventListener(x1,x2),
      HE: x0 => x0.nonce,
      HF: (jsArray, jsArrayOffset, wasmArray, wasmArrayOffset, length) => {
        const setValue = dartInstance.exports.$wasmF32ArraySet;
        for (let i = 0; i < length; i++) {
          setValue(wasmArray, wasmArrayOffset + i, jsArray[jsArrayOffset + i]);
        }
      },
      HG: (wasmFunction,f) => finalizeWrapper(f, function(x0) { return wasmFunction(f,arguments.length,x0) }),
      HH: x0 => x0.hostElement,
      HI: (map, o, v) => map.set(o, v),
      HJ: x0 => x0.duration,
      HK: x0 => x0.read(),
      I: Function.prototype.call.bind(String.prototype.indexOf),
      IB: x0 => x0.index,
      IC: (t, s) => t.set(s),
      ID: (x0,x1) => x0.go(x1),
      IE: () => globalThis.window.flutterConfiguration,
      IF: (jsArray, jsArrayOffset, wasmArray, wasmArrayOffset, length) => {
        const setValue = dartInstance.exports.$wasmF64ArraySet;
        for (let i = 0; i < length; i++) {
          setValue(wasmArray, wasmArrayOffset + i, jsArray[jsArrayOffset + i]);
        }
      },
      IG: x0 => x0.matches,
      IH: (wasmFunction,f) => finalizeWrapper(f, function(x0) { return wasmFunction(f,arguments.length,x0) }),
      II: (map, o) => map.get(o),
      IJ: (x0,x1) => ({frameIndex: x0,completeFramesOnly: x1}),
      IK: x0 => x0.body,
      J: (s, p, i) => s.lastIndexOf(p, i),
      JB: (o, p, r) => o.replace(p, () => r),
      JC: Function.prototype.call.bind(DataView.prototype.setFloat32),
      JD: (x0,x1) => x0.append(x1),
      JE: (x0,x1) => x0.attachShadow(x1),
      JF: (x0,x1) => x0.contains(x1),
      JG: (x0,x1) => x0.matchMedia(x1),
      JH: x0 => ({runApp: x0}),
      JI: () => new WeakMap(),
      JJ: (x0,x1) => x0.decode(x1),
      JK: (x0,x1) => new OffscreenCanvas(x0,x1),
      K: (exn) => {
        if (exn instanceof Error) {
          return exn.stack;
        } else {
          return null;
        }
      },
      KB: s => s.toUpperCase(),
      KC: Function.prototype.call.bind(DataView.prototype.getFloat32),
      KD: (x0,x1) => { x0.textContent = x1 },
      KE: x0 => x0.preventDefault(),
      KF: (s) => +s,
      KG: x0 => x0.matches,
      KH: () => Date.now(),
      KI: x0 => x0.debugSkipFontRetryDelay,
      KJ: x0 => x0.image,
      KK: x0 => x0.assetBase,
      L: o => o === undefined,
      LB: Object.is,
      LC: o => {
        if (o === null || o === undefined) return 0;
        if (o instanceof Float32Array) return 1;
        return 2;
      },
      LD: (ms, c) =>
      setTimeout(() => dartInstance.exports.$invokeCallback(c),ms),
      LE: (x0,x1) => x0.contains(x1),
      LF: x0 => x0.target,
      LG: x0 => x0.timeStamp,
      LH: () => typeof dartUseDateNowForTicks !== "undefined",
      LI: x0 => x0.fontFallbackBaseUrl,
      LJ: x0 => x0.close(),
      LK: x0 => x0.loader,
      M: o => String(o),
      MB: (x0,x1) => x0.test(x1),
      MC: Function.prototype.call.bind(DataView.prototype.getUint32),
      MD: x0 => x0.parentElement,
      ME: (x0,x1) => x0.focus(x1),
      MF: (x0,x1) => x0.dispatchEvent(x1),
      MG: (x0,x1) => x0.hasAttribute(x1),
      MH: () => 1000 * performance.now(),
      MI: (handle) => clearInterval(handle),
      MJ: (x0,x1,x2,x3,x4) => ({type: x0,data: x1,premultiplyAlpha: x2,colorSpaceConversion: x3,preferAnimation: x4}),
      MK: () => globalThis._flutter,
      N: (c) =>
      queueMicrotask(() => dartInstance.exports.$invokeCallback(c)),
      NB: (jsArray, jsArrayOffset, wasmArray, wasmArrayOffset, length) => {
        const setValue = dartInstance.exports.$wasmI8ArraySet;
        for (let i = 0; i < length; i++) {
          setValue(wasmArray, wasmArrayOffset + i, jsArray[jsArrayOffset + i]);
        }
      },
      NC: Function.prototype.call.bind(DataView.prototype.setUint32),
      ND: (x0,x1) => x0.querySelectorAll(x1),
      NE: (x0,x1) => x0.closest(x1),
      NF: (x0,x1) => x0.createEvent(x1),
      NG: x0 => x0.type,
      NH: () => {
        return typeof process != "undefined" &&
               Object.prototype.toString.call(process) == "[object process]" &&
               process.platform == "win32"
      },
      NI: (ms, c) =>
      setInterval(() => dartInstance.exports.$invokeCallback(c), ms),
      NJ: x0 => new window.ImageDecoder(x0),
      O: (x0,x1) => x0.didCreateEngineInitializer(x1),
      OB: (jsArray, jsArrayOffset, wasmArray, wasmArrayOffset, length) => {
        const setValue = dartInstance.exports.$wasmI32ArraySet;
        for (let i = 0; i < length; i++) {
          setValue(wasmArray, wasmArrayOffset + i, jsArray[jsArrayOffset + i]);
        }
      },
      OC: o => {
        if (o === null || o === undefined) return 0;
        if (o instanceof Uint32Array) return 1;
        return 2;
      },
      OD: x0 => x0.length,
      OE: (x0,x1) => x0.getAttribute(x1),
      OF: (x0,x1,x2,x3) => x0.initEvent(x1,x2,x3),
      OG: (x0,x1) => x0.getModifierState(x1),
      OH: () => {
        // On browsers return `globalThis.location.href`
        if (globalThis.location != null) {
          return globalThis.location.href;
        }
        return null;
      },
      OI: () => Date.now(),
      OJ: x0 => x0.name,
      P: (wasmFunction,f) => finalizeWrapper(f, function(x0) { return wasmFunction(f,arguments.length,x0) }),
      PB: Function.prototype.call.bind(String.prototype.toLowerCase),
      PC: Function.prototype.call.bind(DataView.prototype.getInt32),
      PD: (x0,x1) => x0.item(x1),
      PE: x0 => x0.activeElement,
      PF: x0 => x0.readText(),
      PG: x0 => x0.buttons,
      PH: (x0,x1,x2,x3,x4,x5,x6,x7,x8,x9) => x0.drawImage(x1,x2,x3,x4,x5,x6,x7,x8,x9),
      PI: x0 => new WeakRef(x0),
      PJ: x0 => x0.repetitionCount,
      Q: (wasmFunction,f) => finalizeWrapper(f, function() { return wasmFunction(f,arguments.length) }),
      QB: (o, p, r) => o.replaceAll(p, () => r),
      QC: Function.prototype.call.bind(DataView.prototype.setInt32),
      QD: x0 => x0.userAgent,
      QE: (x0,x1) => x0.add(x1),
      QF: x0 => x0.clipboard,
      QG: x0 => x0.ctrlKey,
      QH: (x0,x1) => x0.getContext(x1),
      QI: x0 => x0.deref(),
      QJ: x0 => x0.frameCount,
      R: (x0,x1) => ({initializeEngine: x0,autoStart: x1}),
      RB: x0 => x0.pop(),
      RC: o => {
        if (o === null || o === undefined) return 0;
        if (o instanceof Int32Array) return 1;
        return 2;
      },
      RD: x0 => x0.maxTouchPoints,
      RE: x0 => x0.classList,
      RF: (x0,x1) => x0.writeText(x1),
      RG: x0 => x0.getBoundingClientRect(),
      RH: (x0,x1) => { x0.height = x1 },
      RI: () => globalThis.WeakRef,
      RJ: x0 => x0.selectedTrack,
      S: (wasmFunction,f) => finalizeWrapper(f, function(x0,x1) { return wasmFunction(f,arguments.length,x0,x1) }),
      SB: x0 => x0.flags,
      SC: o => o instanceof Uint16Array,
      SD: x0 => x0.platform,
      SE: x0 => x0.data,
      SF: x0 => x0.unlock(),
      SG: x0 => x0.y,
      SH: (x0,x1) => { x0.width = x1 },
      SI: (a, i) => a.splice(i, 1),
      SJ: x0 => x0.completed,
      T: x0 => new Promise(x0),
      TB: s => s.trim(),
      TC: Function.prototype.call.bind(DataView.prototype.getUint16),
      TD: x0 => x0.navigator,
      TE: x0 => x0.scrollTop,
      TF: (x0,x1) => x0.lock(x1),
      TG: x0 => x0.x,
      TH: (x0,x1) => x0.transferFromImageBitmap(x1),
      TI: a => a.pop(),
      TJ: x0 => x0.ready,
      U: (x0,x1,x2) => x0.call(x1,x2),
      UB: (a, s) => a.join(s),
      UC: Function.prototype.call.bind(DataView.prototype.setUint16),
      UD: s => new Date(s * 1000).getTimezoneOffset() * 60,
      UE: (handle) => clearTimeout(handle),
      UF: x0 => x0.orientation,
      UG: x0 => x0.top,
      UH: x0 => x0.height,
      UI: x0 => x0.id,
      UJ: x0 => x0.tracks,
      V: (constructor, args) => {
        const factoryFunction = constructor.bind.apply(
            constructor, [null, ...args]);
        return new factoryFunction();
      },
      VB: x0 => x0.random(),
      VC: o => o instanceof Int16Array,
      VD: Date.now,
      VE: (x0,x1) => x0.removeAttribute(x1),
      VF: (x0,x1) => x0.querySelector(x1),
      VG: x0 => x0.left,
      VH: x0 => x0.width,
      VI: x0 => x0.offsetHeight,
      VJ: () => globalThis.window.ImageDecoder,
      W: x0 => new Array(x0),
      WB: () => globalThis.Math,
      WC: Function.prototype.call.bind(DataView.prototype.getInt16),
      WD: (x0,x1,x2) => x0.setAttribute(x1,x2),
      WE: (x0,x1) => { x0.value = x1 },
      WF: (x0,x1) => { x0.content = x1 },
      WG: x0 => x0.offsetTop,
      WH: x0 => x0.rasterEndMilliseconds,
      WI: x0 => x0.offsetWidth,
      WJ: (x0,x1) => x0.get(x1),
      X: o => [o],
      XB: (x0,x1) => x0.error(x1),
      XC: Function.prototype.call.bind(DataView.prototype.setInt16),
      XD: (x0,x1,x2,x3) => x0.setProperty(x1,x2,x3),
      XE: (x0,x1) => { x0.value = x1 },
      XF: x0 => x0.head,
      XG: x0 => x0.scrollLeft,
      XH: x0 => x0.rasterStartMilliseconds,
      XI: x0 => x0.stopPropagation(),
      XJ: x0 => x0.headers,
      Y: (o0, o1) => [o0, o1],
      YB: () => globalThis.console,
      YC: o => o instanceof Uint8ClampedArray,
      YD: x0 => x0.style,
      YE: x0 => x0.value,
      YF: (x0,x1) => { x0.name = x1 },
      YG: x0 => x0.offsetLeft,
      YH: x0 => x0.imageBitmaps,
      YI: x0 => x0.disabled,
      YJ: (x0,x1,x2) => x0.setAttribute(x1,x2),
      Z: (o0, o1, o2) => [o0, o1, o2],
      ZB: s => s.trimRight(),
      ZC: o => {
        if (o === null || o === undefined) return 0;
        if (o instanceof Uint8Array) return 1;
        return 2;
      },
      ZD: (x0,x1) => x0.createElement(x1),
      ZE: x0 => x0.selectionDirection,
      ZF: (x0,x1) => { x0.title = x1 },
      ZG: x0 => x0.offsetParent,
      ZH: (x0,x1,x2) => x0.insertBefore(x1,x2),
      ZI: (x0,x1) => { x0.min = x1 },
      ZJ: (x0,x1) => { x0.srcdoc = x1 },
      a: (o0, o1, o2, o3) => [o0, o1, o2, o3],
      aB: (x0,x1,x2,x3) => x0.pushState(x1,x2,x3),
      aC: Function.prototype.call.bind(DataView.prototype.setInt8),
      aD: x0 => x0.body,
      aE: x0 => x0.selectionStart,
      aF: () => globalThis.document,
      aG: x0 => x0.offsetY,
      aH: x0 => x0.canvasKitMaximumSurfaces,
      aI: (x0,x1) => { x0.max = x1 },
      aJ: (x0,x1) => { x0.background = x1 },
      b: (x0,x1,x2) => { x0[x1] = x2 },
      bB: () => ({}),
      bC: Function.prototype.call.bind(DataView.prototype.getInt8),
      bD: x0 => x0.remove(),
      bE: x0 => x0.selectionEnd,
      bF: (x0,x1) => x0.vibrate(x1),
      bG: x0 => x0.offsetX,
      bH: (x0,x1) => x0.fetch(x1),
      bI: (x0,x1) => { x0.disabled = x1 },
      bJ: (x0,x1) => { x0.height = x1 },
      c: o => o,
      cB: (o, p, v) => o[p] = v,
      cC: o => {
        if (o === null || o === undefined) return 0;
        if (o instanceof Int8Array) return 1;
        return 2;
      },
      cD: (x0,x1) => x0.getPropertyValue(x1),
      cE: x0 => x0.value,
      cF: (o, p) => p in o,
      cG: x0 => x0.deltaMode,
      cH: x0 => x0.arrayBuffer(),
      cI: (x0,x1) => { x0.scrollLeft = x1 },
      cJ: (x0,x1) => { x0.width = x1 },
      d: (o, p) => o[p],
      dB: () => [],
      dC: (o, start, length) => new Float64Array(o.buffer, o.byteOffset + start, length),
      dD: (x0,x1) => x0.warn(x1),
      dE: x0 => x0.selectionDirection,
      dF: x0 => x0.arrayBuffer(),
      dG: x0 => x0.deltaY,
      dH: x0 => x0.ok,
      dI: (x0,x1) => { x0.spellcheck = x1 },
      dJ: (x0,x1) => { x0.border = x1 },
      e: () => globalThis,
      eB: (a, i) => a.push(i),
      eC: (o, start, length) => new Float32Array(o.buffer, o.byteOffset + start, length),
      eD: x0 => x0.console,
      eE: x0 => x0.selectionStart,
      eF: o => {
        if (o === null || o === undefined) return 0;
        if (o instanceof ArrayBuffer) return 1;
        if (globalThis.SharedArrayBuffer !== undefined &&
            o instanceof SharedArrayBuffer) {
          return 2;
        }
        return 3;
      },
      eG: x0 => x0.deltaX,
      eH: () => globalThis.window,
      eI: (x0,x1) => { x0.disabled = x1 },
      eJ: x0 => x0.style,
      f: (wasmFunction,f) => finalizeWrapper(f, function(x0) { return wasmFunction(f,arguments.length,x0) }),
      fB: b => !!b,
      fC: (o, start, length) => new Uint32Array(o.buffer, o.byteOffset + start, length),
      fD: (x0,x1) => { x0.id = x1 },
      fE: x0 => x0.selectionEnd,
      fF: x0 => x0.status,
      fG: x0 => x0.wheelDeltaY,
      fH: x0 => new Uint8Array(x0),
      fI: (o, offsetInBytes, lengthInBytes) => {
        var dst = new ArrayBuffer(lengthInBytes);
        new Uint8Array(dst).set(new Uint8Array(o, offsetInBytes, lengthInBytes));
        return new DataView(dst);
      },
      fJ: (x0,x1) => { x0.title = x1 },
      g: (wasmFunction,f) => finalizeWrapper(f, function(x0) { return wasmFunction(f,arguments.length,x0) }),
      gB: x0 => new Int8Array(x0),
      gC: (o, start, length) => new Int32Array(o.buffer, o.byteOffset + start, length),
      gD: (x0,x1) => x0.requestAnimationFrame(x1),
      gE: (x0,x1) => { x0.name = x1 },
      gF: (x0,x1) => x0.fetch(x1),
      gG: x0 => x0.wheelDeltaX,
      gH: (x0,x1,x2) => x0.set(x1,x2),
      gI: (a, s, e) => a.slice(s, e),
      gJ: x0 => x0.firstElementChild,
      h: (x0,x1) => ({addView: x0,removeView: x1}),
      hB: (jsArray, jsArrayOffset, wasmArray, wasmArrayOffset, length) => {
        const getValue = dartInstance.exports.$wasmI8ArrayGet;
        for (let i = 0; i < length; i++) {
          jsArray[jsArrayOffset + i] = getValue(wasmArray, wasmArrayOffset + i);
        }
      },
      hC: (o, start, length) => new Uint16Array(o.buffer, o.byteOffset + start, length),
      hD: (wasmFunction,f) => finalizeWrapper(f, function(x0) { return wasmFunction(f,arguments.length,x0) }),
      hE: (x0,x1) => { x0.placeholder = x1 },
      hF: x0 => x0.content,
      hG: x0 => x0.bottom,
      hH: x0 => x0.buffer,
      hI: x0 => new Blob(x0),
      hJ: (x0,x1) => x0.getRandomValues(x1),
      i: (x0,x1) => x0.exec(x1),
      iB: x0 => new Uint8Array(x0),
      iC: (o, start, length) => new Int16Array(o.buffer, o.byteOffset + start, length),
      iD: x0 => x0.now(),
      iE: (x0,x1) => { x0.autocomplete = x1 },
      iF: x0 => x0.document,
      iG: x0 => x0.right,
      iH: x0 => x0.wasmMemory,
      iI: x0 => globalThis.URL.createObjectURL(x0),
      iJ: () => globalThis.crypto,
      j: x0 => x0.length,
      jB: x0 => new Uint8ClampedArray(x0),
      jC: (o, start, length) => new Uint8ClampedArray(o.buffer, o.byteOffset + start, length),
      jD: x0 => x0.performance,
      jE: (x0,x1) => { x0.type = x1 },
      jF: x0 => x0.language,
      jG: x0 => x0.clientY,
      jH: () => globalThis.window._flutter_skwasmInstance,
      jI: (x0,x1) => x0.append(x1),
      jJ: l => new DataView(new ArrayBuffer(l)),
      k: o => o,
      kB: x0 => new Int16Array(x0),
      kC: (o, start, length) => new Int8Array(o.buffer, o.byteOffset + start, length),
      kD: (x0,x1) => x0.unregister(x1),
      kE: (x0,x1) => { x0.name = x1 },
      kF: (x0,x1,x2,x3) => x0.register(x1,x2,x3),
      kG: x0 => x0.clientX,
      kH: Function.prototype.call.bind(DataView.prototype.setBigInt64),
      kI: x0 => x0.click(),
      kJ: x0 => x0.nextSibling,
      l: o => {
        if (o === undefined || o === null) return 0;
        if (typeof o === 'number') return 1;
        return 2;
      },
      lB: x0 => new Uint16Array(x0),
      lC: x0 => x0.history,
      lD: () => globalThis.window.FinalizationRegistry,
      lE: (x0,x1) => { x0.placeholder = x1 },
      lF: (x0,x1,x2,x3) => x0.addEventListener(x1,x2,x3),
      lG: x0 => x0.changedTouches,
      lH: Function.prototype.call.bind(DataView.prototype.getBigInt64),
      lI: x0 => x0.remove(),
      lJ: (x0,x1) => x0.debug(x1),
      m: (x0,x1) => { x0.lastIndex = x1 },
      mB: x0 => new Int32Array(x0),
      mC: () => globalThis.window,
      mD: (wasmFunction,f) => finalizeWrapper(f, function(x0) { return wasmFunction(f,arguments.length,x0) }),
      mE: (x0,x1) => { x0.scrollTop = x1 },
      mF: (x0,x1) => x0.querySelector(x1),
      mG: x0 => x0.key,
      mH: (o, start, length) => new BigInt64Array(o.buffer, o.byteOffset + start, length),
      mI: x0 => globalThis.URL.revokeObjectURL(x0),
      mJ: x0 => x0.hostElement,
      n: (s, m) => {
        try {
          return new RegExp(s, m);
        } catch (e) {
          return String(e);
        }
      },
      nB: (jsArray, jsArrayOffset, wasmArray, wasmArrayOffset, length) => {
        const getValue = dartInstance.exports.$wasmI32ArrayGet;
        for (let i = 0; i < length; i++) {
          jsArray[jsArrayOffset + i] = getValue(wasmArray, wasmArrayOffset + i);
        }
      },
      nC: x0 => x0.search,
      nD: x0 => new window.FinalizationRegistry(x0),
      nE: x0 => x0.tagName,
      nF: (x0,x1) => x0.querySelectorAll(x1),
      nG: x0 => x0.identifier,
      nH: (x0,x1,x2) => x0.slice(x1,x2),
      nI: x0 => x0.body,
      nJ: x0 => x0.location,
      o: o => o instanceof RegExp,
      oB: x0 => new Uint32Array(x0),
      oC: o => {
        if (o === null || o === undefined) return 0;
        if (typeof(o) === 'string') return 1;
        return 2;
      },
      oD: x0 => x0.scale,
      oE: (x0,x1,x2) => x0.setSelectionRange(x1,x2),
      oF: x0 => x0.tabIndex,
      oG: x0 => x0.touches,
      oH: (x0,x1) => x0.decode(x1),
      oI: () => globalThis.document,
      oJ: (x0,x1) => x0.getModifierState(x1),
      p: o => o,
      pB: x0 => new Float32Array(x0),
      pC: x0 => x0.location,
      pD: x0 => x0.visualViewport,
      pE: (x0,x1,x2) => x0.setSelectionRange(x1,x2),
      pF: x0 => x0.parentNode,
      pG: x0 => x0.pressure,
      pH: (x0,x1) => x0.adoptText(x1),
      pI: (x0,x1) => { x0.download = x1 },
      pJ: x0 => x0.metaKey,
      q: o => {
        if (o === undefined || o === null) return 0;
        if (typeof o === 'boolean') return 1;
        return 2;
      },
      qB: (jsArray, jsArrayOffset, wasmArray, wasmArrayOffset, length) => {
        const getValue = dartInstance.exports.$wasmF32ArrayGet;
        for (let i = 0; i < length; i++) {
          jsArray[jsArrayOffset + i] = getValue(wasmArray, wasmArrayOffset + i);
        }
      },
      qC: x0 => x0.pathname,
      qD: x0 => x0.devicePixelRatio,
      qE: x0 => x0.visibilityState,
      qF: x0 => x0.clientY,
      qG: x0 => x0.tiltY,
      qH: x0 => x0.first(),
      qI: (x0,x1) => { x0.href = x1 },
      qJ: x0 => x0.altKey,
      r: x0 => x0.dotAll,
      rB: x0 => new Float64Array(x0),
      rC: (x0,x1,x2,x3) => x0.replaceState(x1,x2,x3),
      rD: (d, digits) => d.toFixed(digits),
      rE: x0 => x0.hasFocus(),
      rF: x0 => x0.clientX,
      rG: x0 => x0.tiltX,
      rH: x0 => x0.next(),
      rI: (x0,x1) => x0.createElement(x1),
      rJ: x0 => x0.ctrlKey,
      s: x0 => x0.unicode,
      sB: (jsArray, jsArrayOffset, wasmArray, wasmArrayOffset, length) => {
        const getValue = dartInstance.exports.$wasmF64ArrayGet;
        for (let i = 0; i < length; i++) {
          jsArray[jsArrayOffset + i] = getValue(wasmArray, wasmArrayOffset + i);
        }
      },
      sC: o => {
        const proto = Object.getPrototypeOf(o);
        return proto === Object.prototype || proto === null;
      },
      sD: x0 => x0.maxHeight,
      sE: x0 => x0.relatedTarget,
      sF: x0 => x0.shiftKey,
      sG: x0 => x0.pointerType,
      sH: x0 => x0.current(),
      sI: x0 => ({type: x0}),
      sJ: x0 => x0.isComposing,
      t: x0 => x0.ignoreCase,
      tB: x0 => new ArrayBuffer(x0),
      tC: o => Object.keys(o),
      tD: x0 => x0.maxWidth,
      tE: s => {
        if (/[[\]{}()*+?.\\^$|]/.test(s)) {
            s = s.replace(/[[\]{}()*+?.\\^$|]/g, '\\$&');
        }
        return s;
      },
      tF: x0 => x0.disconnect(),
      tG: x0 => x0.pointerId,
      tH: (x0,x1) => new Intl.v8BreakIterator(x0,x1),
      tI: (x0,x1) => new Blob(x0,x1),
      tJ: x0 => x0.code,
      u: x0 => x0.multiline,
      uB: (x0,x1,x2) => new Uint8Array(x0,x1,x2),
      uC: o => typeof o === 'function' && o[jsWrappedDartFunctionSymbol] === true,
      uD: x0 => x0.minHeight,
      uE: x0 => x0.keyCode,
      uF: x0 => new Intl.Locale(x0),
      uG: x0 => x0.getCoalescedEvents(),
      uH: x0 => x0.v8BreakIterator,
      uI: (x0,x1,x2) => x0.open(x1,x2),
      uJ: x0 => x0.repeat,
      v: (string, token) => string.split(token),
      vB: (x0,x1,x2) => new DataView(x0,x1,x2),
      vC: f => f.dartFunction,
      vD: x0 => x0.minWidth,
      vE: (x0,x1) => x0.scrollIntoView(x1),
      vF: x0 => x0.region,
      vG: x0 => x0.blur(),
      vH: () => globalThis.Intl,
      vI: x0 => x0.close(),
      vJ: (wasmFunction,f) => finalizeWrapper(f, function(x0) { return wasmFunction(f,arguments.length,x0) }),
      w: o => o instanceof Array,
      wB: (o, p) => o[p],
      wC: (wasmFunction,f) => finalizeWrapper(f, function(x0) { return wasmFunction(f,arguments.length,x0) }),
      wD: x0 => x0.height,
      wE: x0 => x0.multiViewEnabled,
      wF: x0 => x0.script,
      wG: x0 => x0.button,
      wH: (x0,x1) => x0.segment(x1),
      wI: (o, p, v) => o[p] = v,
      wJ: x0 => x0.userAgent,
      x: (a, i) => a[i],
      xB: (o) => new DataView(o.buffer, o.byteOffset, o.byteLength),
      xC: (wasmFunction,f) => finalizeWrapper(f, function(x0,x1) { return wasmFunction(f,arguments.length,x0,x1) }),
      xD: x0 => x0.width,
      xE: x0 => x0.parent,
      xF: x0 => x0.language,
      xG: (x0,x1) => x0.prepend(x1),
      xH: x0 => x0.index,
      xI: (x0,x1,x2,x3,x4,x5) => x0.createImageBitmap(x1,x2,x3,x4,x5),
      xJ: x0 => x0.navigator,
      y: a => a.length,
      yB: Function.prototype.call.bind(Object.getOwnPropertyDescriptor(DataView.prototype, 'byteLength').get),
      yC: (p, s, f) => p.then(s, (e) => f(e, e === undefined)),
      yD: x0 => x0.screen,
      yE: (x0,x1) => x0.replaceWith(x1),
      yF: x0 => x0.languages,
      yG: x0 => x0.innerHeight,
      yH: x0 => x0.next(),
      yI: (x0,x1,x2) => x0.createImageBitmap(x1,x2),
      yJ: (x0,x1,x2,x3) => x0.open(x1,x2,x3),
      z: (string, times) => string.repeat(times),
      zB: Function.prototype.call.bind(DataView.prototype.setFloat64),
      zC: (o, i) => o[i],
      zD: s => {
        if (!/^\s*[+-]?(?:Infinity|NaN|(?:\.\d+|\d+(?:\.\d*)?)(?:[eE][+-]?\d+)?)\s*$/.test(s)) {
          return NaN;
        }
        return parseFloat(s);
      },
      zE: (x0,x1) => { x0.className = x1 },
      zF: (x0,x1) => x0.observe(x1),
      zG: x0 => x0.height,
      zH: x0 => x0.value,
      zI: (x0,x1) => x0.createImageBitmap(x1),
      zJ: x0 => x0.extraAssets,

    };

    const baseImports = {
      _: dart2wasm,
      Math: Math,
      Date: Date,
      Object: Object,
      Array: Array,
      Reflect: Reflect,
      WebAssembly: {
        JSTag: WebAssembly.JSTag,
      },
      "": new Proxy({}, { get(_, prop) { return prop; } }),

    };

    

    dartInstance = await WebAssembly.instantiate(this.module, {
      ...baseImports,
      ...additionalImports,
      
    });

    return new InstantiatedApp(this, dartInstance);
  }
}

class InstantiatedApp {
  constructor(compiledApp, instantiatedModule) {
    this.compiledApp = compiledApp;
    this.instantiatedModule = instantiatedModule;
  }

  // Call the main function with the given arguments.
  invokeMain(...args) {
    this.instantiatedModule.exports.$invokeMain(args);
  }
}
