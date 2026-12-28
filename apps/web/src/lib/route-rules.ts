import { editorHref, TEMPLATE_PATHNAME, WORKSPACE_PATHNAME } from "./routes";

// The app used to live under /platform: the library at /platform, the editor at
// /platform/editor, and the templates at /platform/template. The editor id rode
// in the query (?id=) and, in the oldest links, in the path.
const LEGACY_PLATFORM_PATH =
  /^(\/id)?\/platform(?:\/(template)|\/editor(?:\/([^/]+))?)?\/?$/;

// /editor was the workspace before it moved to /workspace: the library at
// /editor, a résumé at /editor/<id>, and before that at /editor?id=<id>.
const LEGACY_EDITOR_PATH =
  /^(\/(?:id|fr|es|de|pt|zh))?\/editor(?:\/([^/]+))?\/?$/;

// The AI assistant guide went with the desktop app. Its readers land on the
// guide index instead of a 404.
const RETIRED_GUIDE_PATH =
  /^(\/(?:id|fr|es|de|pt|zh))?\/guide\/write-your-resume-with-ai\/?$/;

/**
 * Sent by the service worker when it downloads a page to keep offline. The
 * Worker then serves each page at its own address, with no language redirect.
 */
export const PRECACHE_HEADER = "x-lanjut-precache";

// /workspace/<id>: no file exists per résumé, so the one workspace page answers.
const WORKSPACE_DOCUMENT_PATH =
  /^(\/(?:id|fr|es|de|pt|zh))?\/workspace\/[^/]+\/?$/;

function legacyId(pathId: string | undefined, url: URL) {
  return pathId === undefined
    ? url.searchParams.get("id")
    : decodeURIComponent(pathId);
}

function editorTarget(prefix: string, id: string | null, url: URL) {
  const pathname = id === null ? WORKSPACE_PATHNAME : editorHref(id);
  const target = new URL(`${prefix}${pathname}`, url);
  target.search = url.search;
  target.searchParams.delete("id");
  return target;
}

/**
 * Where an address from an older layout now lives, with the rest of its query
 * kept. Null when the address is current.
 */
export function legacyTarget(url: URL): URL | null {
  const platform = LEGACY_PLATFORM_PATH.exec(url.pathname);
  if (platform) {
    const [, prefix = "", template, pathId] = platform;
    if (template) {
      const target = new URL(`${prefix}${TEMPLATE_PATHNAME}`, url);
      target.search = url.search;
      return target;
    }
    return editorTarget(prefix, legacyId(pathId, url), url);
  }

  const editor = LEGACY_EDITOR_PATH.exec(url.pathname);
  if (editor) {
    const [, prefix = "", pathId] = editor;
    return editorTarget(prefix, legacyId(pathId, url), url);
  }

  const guide = RETIRED_GUIDE_PATH.exec(url.pathname);
  if (guide) return new URL(`${guide[1] ?? ""}/guide`, url);
  return null;
}

/**
 * The static page that answers a client-routed address: `/workspace/<id>` is
 * served by the workspace page, which reads the id from the path. Null when the
 * address has its own file.
 */
export function appPageFor(pathname: string): string | null {
  const document = WORKSPACE_DOCUMENT_PATH.exec(pathname);
  if (!document) return null;
  return `${document[1] ?? ""}${WORKSPACE_PATHNAME}`;
}
