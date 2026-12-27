import { defineConfig } from "vitest/config";

/**
 * One test run for the whole workspace, with one coverage floor.
 *
 * Each project keeps its own `vitest.config.ts` for its environment, and
 * `moon run <project>:test` runs one of them alone. This file runs them all
 * together, so coverage is measured once.
 */
export default defineConfig({
  test: {
    projects: ["packages/*/vitest.config.ts", "apps/*/vitest.config.ts"],
    coverage: {
      provider: "v8",
      include: ["packages/resume/src/**/*.ts", "apps/web/src/lib/**/*.ts"],
      reporter: ["text-summary"],
      // The floor: the coverage of the first tests on 2026-12-28, rounded
      // down. Raise a number when the coverage goes up. Never lower one.
      thresholds: {
        statements: 16,
        branches: 15,
        functions: 15,
        lines: 17,
      },
    },
  },
});
