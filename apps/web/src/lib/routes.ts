/**
 * The workspace. `/workspace` is the résumé library and `/workspace/<id>` opens
 * that résumé in the editor. Both are served by the one workspace page; the
 * client router reads the id from the path.
 */
export const WORKSPACE_PATHNAME = "/workspace";

/** The client route for one résumé in the editor. */
export const WORKSPACE_DOCUMENT_ROUTE = `${WORKSPACE_PATHNAME}/:id`;

/** The cover letters. `/letter/<id>` opens one, from the one letter page. */
export const LETTER_PATHNAME = "/letter";
export const LETTER_DOCUMENT_ROUTE = `${LETTER_PATHNAME}/:id`;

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
type LetterHref = `${typeof LETTER_PATHNAME}/${string}`;

/** A saved document that an address opens. */
export interface DocumentRef {
  kind: "resume" | "letter";
  id: string;
}

function decoded(segment: string): string {
  try {
    return decodeURIComponent(segment);
  } catch {
    return segment;
  }
}

/** The document that an app path without its locale prefix opens, if any. */
export function documentOf(pathname: string): DocumentRef | undefined {
  const match = /^\/(workspace|letter)\/([^/]+)$/.exec(pathname);
  if (!match?.[2]) return undefined;
  const kind = match[1] === "letter" ? "letter" : "resume";
  return { kind, id: decoded(match[2]) };
}

/**
 * Whether a move leads to another page of the app. A move between two
 * documents of one kind stays in the editor, so only the document changes.
 */
export function isPageMove(from: string, to: string): boolean {
  const left = documentOf(from);
  if (left) return documentOf(to)?.kind !== left.kind;
  return from !== to;
}

/** Builds the editor address. Every link and redirect into the editor goes through here. */
export function editorHref(id: string): EditorHref {
  return `${WORKSPACE_PATHNAME}/${encodeURIComponent(id)}`;
}

/** Builds the address of one cover letter. */
export function letterHref(id: string): LetterHref {
  return `${LETTER_PATHNAME}/${encodeURIComponent(id)}`;
}
