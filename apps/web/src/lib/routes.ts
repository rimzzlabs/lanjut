/**
 * The workspace. `/workspace` is the résumé library and `/workspace/<id>` opens
 * that résumé in the editor. Both are served by the one workspace page; the
 * client router reads the id from the path.
 */
export const WORKSPACE_PATHNAME = "/workspace";

/** The client route for one résumé in the editor. */
export const WORKSPACE_DOCUMENT_ROUTE = `${WORKSPACE_PATHNAME}/:id`;

export const TEMPLATE_PATHNAME = "/template";

/** The profiles: the personal information and summary that fill new résumés. */
export const PROFILE_PATHNAME = "/profile";

/** The job tracker: each job applied to, beside the résumé sent. */
export const TRACKER_PATHNAME = "/tracker";

/** The release history. It renders inside the app shell and is indexed. */
export const CHANGELOG_PATHNAME = "/changelog";
export const PRIVACY_PATHNAME = "/privacy";
export const DOWNLOAD_PATHNAME = "/download";

type EditorHref = `${typeof WORKSPACE_PATHNAME}/${string}`;

/** The résumé that an app path without its locale prefix opens, if it opens one. */
export function editorIdOf(pathname: string): string | undefined {
  const match = /^\/workspace\/([^/]+)$/.exec(pathname);
  if (!match?.[1]) return undefined;
  try {
    return decodeURIComponent(match[1]);
  } catch {
    return match[1];
  }
}

/**
 * Whether a move leads to another page of the app. A move between two résumés
 * stays in the editor, so only the document changes.
 */
export function isPageMove(from: string, to: string): boolean {
  if (editorIdOf(from) !== undefined) return editorIdOf(to) === undefined;
  return from !== to;
}

/** Builds the editor address. Every link and redirect into the editor goes through here. */
export function editorHref(id: string): EditorHref {
  return `${WORKSPACE_PATHNAME}/${encodeURIComponent(id)}`;
}
