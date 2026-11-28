import { defineConfig } from "vite";
import solid from "@solidjs/vite-plugin";

// base "./" so the build also works from any path; data/ is copied from public/.
export default defineConfig({ base: "./", plugins: [solid()], build: { target: "es2022" } });
