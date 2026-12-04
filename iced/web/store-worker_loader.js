// Starts the store worker (FAIRNESS B11). It is trunk's loader shim plus a catch: the shim drops
// wasm_bindgen's promise, so a failed load of the worker's wasm would leave the page waiting for a
// store forever. Rethrown outside the promise, the failure is an uncaught error in the worker,
// which fires the page's `error` event on the Worker, and the page falls back to an empty store.
importScripts("./store-worker.js");
wasm_bindgen("./store-worker_bg.wasm").catch((e) => setTimeout(() => { throw e; }));
