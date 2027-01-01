import { readFile } from "node:fs/promises";
import { fileURLToPath } from "node:url";
import tailwindcss from "@tailwindcss/vite";
import { createServer, type ViteDevServer } from "vite";
import type { renderResumePdf as RenderResumePdf } from "@/components/editor/takumi/render-resume-pdf";
import type { renderLetterPdf as RenderLetterPdf } from "@/components/letter/render-letter-pdf";

const ROOT = fileURLToPath(new URL("..", import.meta.url));

export interface TakumiRenderer {
  render: typeof RenderResumePdf;
  renderLetter: typeof RenderLetterPdf;
  readFontFile: (file: string) => Promise<Uint8Array>;
  close: () => Promise<void>;
}

/**
 * Loads the Takumi PDF renderer through Vite, the way the app bundles it, so
 * the stylesheet it imports with `?inline` is compiled by Tailwind exactly as
 * in the browser build.
 */
export async function loadTakumiRenderer(): Promise<TakumiRenderer> {
  const server: ViteDevServer = await createServer({
    root: ROOT,
    configFile: false,
    logLevel: "error",
    appType: "custom",
    server: { middlewareMode: true, hmr: false },
    plugins: [tailwindcss()],
    resolve: { alias: { "@": `${ROOT}src` } },
  });
  const module = await server.ssrLoadModule(
    "/src/components/editor/takumi/render-resume-pdf.ts",
  );
  const letter = await server.ssrLoadModule(
    "/src/components/letter/render-letter-pdf.ts",
  );
  return {
    render: module.renderResumePdf,
    renderLetter: letter.renderLetterPdf,
    readFontFile: async (file) =>
      new Uint8Array(await readFile(`${ROOT}public/fonts/${file}`)),
    close: () => server.close(),
  };
}
