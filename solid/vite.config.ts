import solid from "@solidjs/vite-plugin";
import { defineConfig } from "vite";

// base "./" so the build loads from any path; the app fetches store/… relative to the page.
export default defineConfig({
  base: "./",
  plugins: [solid()],
  worker: { format: "es" },
  build: { target: "es2022", outDir: "../builds/solid", emptyOutDir: true },
  server: { fs: { allow: [".."] } },
});
