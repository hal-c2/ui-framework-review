import { render } from "@solidjs/web";
import { App } from "./App.tsx";
import { loadStore } from "./loader.ts";
import { app } from "./state.ts";
import "./styles.css";

render(() => <App />, document.getElementById("root")!);

// The shell paints first; the list fills in once the workers have read the store.
loadStore().then((loaded) => {
  app.load(loaded);
  performance.mark("store-loaded");
  requestAnimationFrame(() => performance.mark("rows-painted"));
});
