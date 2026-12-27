import { fileURLToPath } from "node:url";
import { defineProject } from "vitest/config";

// The pure modules of the app: no DOM, no Astro, no React.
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
