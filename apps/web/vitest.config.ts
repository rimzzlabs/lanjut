import { fileURLToPath } from "node:url";
import { defineProject } from "vitest/config";

// The pure modules of the app and the Worker's feedback endpoints run in Node.
// A `.test.tsx` file renders React parts and names happy-dom as its
// environment. It has no layout.
export default defineProject({
  resolve: {
    alias: { "@": fileURLToPath(new URL("./src", import.meta.url)) },
  },
  test: {
    name: "web",
    environment: "node",
    include: ["tests/**/*.test.{ts,tsx}"],
  },
});
