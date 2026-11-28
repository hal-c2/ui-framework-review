// Added for the site (no rebuild). skwasm runs multi-threaded only in a cross-origin isolated page,
// which needs COOP and COEP response headers, and GitHub Pages sets no headers. This service
// worker, scoped to this build's directory, adds them to every response it passes on; index.html
// registers it and reloads once, so the page itself arrives with the headers.
self.addEventListener("install", () => self.skipWaiting());
self.addEventListener("activate", (event) => event.waitUntil(self.clients.claim()));
self.addEventListener("fetch", (event) => {
  const req = event.request;
  if (req.cache === "only-if-cached" && req.mode !== "same-origin") return;
  event.respondWith((async () => {
    const res = await fetch(req);
    if (res.status === 0) return res; // opaque: its headers cannot be changed
    const headers = new Headers(res.headers);
    headers.set("Cross-Origin-Opener-Policy", "same-origin");
    headers.set("Cross-Origin-Embedder-Policy", "require-corp");
    headers.set("Cross-Origin-Resource-Policy", "same-origin");
    return new Response(res.body, { status: res.status, statusText: res.statusText, headers });
  })());
});
