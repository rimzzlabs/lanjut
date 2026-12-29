import { fileURLToPath } from "node:url";
import { defineProject } from "vitest/config";

// The pure modules of the app and the Worker's feedback endpoints: no DOM and
// no Astro.
export default defineProject({
  resolve: {
    alias: { "@": fileURLToPath(new URL("./src", import.meta.url)) },
  },
  test: {
    name: "web",
    environment: "node",
    include: ["tests/**/*.test.ts"],
  },
});
