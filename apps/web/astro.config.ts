import react from "@astrojs/react";
import sitemap from "@astrojs/sitemap";
import { stripLocale } from "@lanjut/i18n/routing";
import { A, F, O, pipe } from "@mobily/ts-belt";
import tailwindcss from "@tailwindcss/vite";
import type { AstroIntegration } from "astro";
import { defineConfig, envField, fontProviders } from "astro/config";
import type { Plugin } from "vite";
import { serviceWorker } from "./service-worker/build";
import { islandMessages } from "./src/i18n/island-messages-plugin";
import { appPageFor, legacyTarget } from "./src/lib/route-rules";
import { INDEXED_PATHS, publicPath } from "./src/lib/seo";

const pathOf = (url: string) => publicPath(new URL(url).pathname);

/**
 * The Worker routes page requests in production: it forwards older addresses,
 * and serves the workspace page for /workspace/<id> and for the cover letters
 * under it. Pages in `astro dev` never pass through it, so the dev server
 * applies the same rules here. It reads the raw request, because Astro hides
 * the query of a static page.
 */
function appRoutesInDev(): Plugin {
  return {
    name: "lanjut:app-routes",
    configureServer(server) {
      server.middlewares.use(function routeAppPage(request, response, next) {
        const url = new URL(request.url ?? "/", "http://localhost");
        const target = legacyTarget(url);
        if (target) {
          response.writeHead(301, {
            Location: `${target.pathname}${target.search}`,
          });
          response.end();
          return;
        }
        const page = appPageFor(url.pathname);
        if (page) request.url = `${page}${url.search}`;
        next();
      });
    },
  };
}

/**
 * Vite trusts a dependency cache whose hashes match, even when it is not
 * complete. The first load then gets 504 answers while Vite bundles the rest,
 * so each dev start builds the cache again. `astro dev --force` does not do
 * this: it clears the content cache only. `ownCacheForSync` protects the cache
 * after the start.
 */
function freshDepsInDev(): AstroIntegration {
  return {
    name: "lanjut:fresh-deps",
    hooks: {
      "astro:config:setup": (setup) => {
        if (setup.command !== "dev") return;
        setup.updateConfig({ vite: { optimizeDeps: { force: true } } });
      },
    },
  };
}

/**
 * `astro check`, `astro sync`, and `astro build` start a short Vite server that
 * bundles a few libraries only. In a shared cache folder it deletes the files
 * that an open dev server needs, and that server then answers 504 for them.
 * Only the short server turns the discovery of libraries off.
 */
function ownCacheForSync(): Plugin {
  return {
    name: "lanjut:own-cache-for-sync",
    config(config) {
      if (!config.optimizeDeps?.noDiscovery) return;
      return { cacheDir: "node_modules/.vite-sync" };
    },
  };
}

export default defineConfig({
  site: "https://lanjut.org",
  // Pages land where their source sits: template.astro becomes template.html, and id/404.astro the localized id/404.html.
  build: { format: "preserve" },
  trailingSlash: "ignore",
  server: { port: 4321 },
  // Read at build time only, for the contributor list on the landing page.
  env: {
    schema: {
      GITHUB_TOKEN: envField.string({
        context: "server",
        access: "secret",
        optional: true,
      }),
    },
  },
  devToolbar: { enabled: false },
  integrations: [
    react({
      babel: { plugins: [["babel-plugin-react-compiler", { target: "19" }]] },
    }),
    serviceWorker(),
    freshDepsInDev(),
    sitemap({
      filter: (page) => A.includes(INDEXED_PATHS, stripLocale(pathOf(page))),
      i18n: {
        defaultLocale: "en",
        locales: {
          en: "en",
          id: "id",
          fr: "fr",
          es: "es",
          de: "de",
          pt: "pt",
          zh: "zh",
        },
      },
      // Every entry names the English page as x-default. No lastmod:
      // a build time on every page tells a crawler nothing.
      serialize: (item) => ({
        ...item,
        links: pipe(
          item.links ?? [],
          A.find((link) => link.lang === "en"),
          O.mapWithDefault(item.links ?? [], (english) =>
            A.append(item.links ?? [], {
              lang: "x-default",
              url: english.url,
            }),
          ),
          F.toMutable,
        ),
      }),
    }),
  ],
  // Google, like next/font before it: the files carry the weight axis only.
  // Fontsource ships Fraunces with its optical-size axis, which narrows the
  // display headings.
  fonts: [
    {
      provider: fontProviders.google(),
      name: "Inter",
      cssVariable: "--font-sans",
      weights: ["100 900"],
      styles: ["normal"],
      subsets: ["latin"],
    },
    {
      provider: fontProviders.google(),
      name: "Geist",
      cssVariable: "--font-geist-sans",
      weights: ["100 900"],
      styles: ["normal"],
      subsets: ["latin"],
    },
    {
      provider: fontProviders.google(),
      name: "Geist Mono",
      cssVariable: "--font-geist-mono",
      weights: ["100 900"],
      styles: ["normal"],
      subsets: ["latin"],
    },
    {
      provider: fontProviders.google(),
      name: "Plus Jakarta Sans",
      cssVariable: "--font-brand",
      weights: ["600 800"],
      styles: ["normal"],
      subsets: ["latin"],
    },
    {
      provider: fontProviders.google(),
      name: "Martian Mono",
      cssVariable: "--font-machine",
      weights: ["100 800"],
      styles: ["normal"],
      subsets: ["latin"],
    },
    {
      provider: fontProviders.google(),
      name: "Fraunces",
      cssVariable: "--font-display",
      weights: ["100 900"],
      styles: ["normal"],
      subsets: ["latin"],
    },
  ],
  vite: {
    plugins: [
      tailwindcss(),
      appRoutesInDev(),
      islandMessages(),
      ownCacheForSync(),
    ],
    // The PDF worker loads its modules on demand, which needs ES output. A
    // build gives workers only the plugins listed here, and the PDF styles
    // import the compiled app stylesheet.
    worker: { format: "es", plugins: () => [tailwindcss()] },
    // The app pages load their code on demand. Vite would find a page's
    // libraries only on its first visit, bundle them again, and answer the
    // old request with "504 Outdated Optimize Dep", which blanks the page.
    // Scanning every source file at startup bundles them all once.
    optimizeDeps: { entries: ["src/**/*.{astro,tsx}"] },
    // nextstepjs ships extensionless ESM imports, which Node cannot load
    // during prerender. Bundling it lets Vite resolve them.
    ssr: { noExternal: ["nextstepjs"] },
    environments: {
      prerender: { resolve: { noExternal: ["nextstepjs"] } },
    },
    build: {
      rollupOptions: {
        onwarn(warning, warn) {
          if (warning.code === "MODULE_LEVEL_DIRECTIVE") return;
          warn(warning);
        },
      },
    },
    server: {
      // The feedback relay runs in the Worker; `pnpm dev` starts it beside Astro.
      proxy: { "/api": { target: "http://localhost:8787" } },
    },
  },
});
