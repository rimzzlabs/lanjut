/**
 * The workspace. `/workspace` is the résumé library and `/workspace/<id>` opens
 * that résumé in the editor. One of its cover letters is
 * `/workspace/<id>/letter/<id>`, and with no letter id the address goes on to
 * the most recent one (`lettersLanding`). The
 * one workspace page serves them all; the client reads the ids from the path.
 */
export const WORKSPACE_PATHNAME = "/workspace";

/**
 * The client route of the editor, for a résumé and for its letters, so the
 * editor stays mounted between them. `documentOf` reads what the path names.
 */
export const WORKSPACE_DOCUMENT_ROUTE = `${WORKSPACE_PATHNAME}/:id/*?`;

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
type LettersHref = `${EditorHref}/letter`;
type LetterHref = `${LettersHref}/${string}`;

/** What an address of the editor names. */
export interface DocumentRef {
  /** The résumé. */
  id: string;
  /** The address is in its cover letters, also when it names none of them. */
  letters: boolean;
  letterId?: string;
}

const DOCUMENT_PATH = /^\/workspace\/([^/]+)(\/letter(?:\/([^/]+))?)?\/?$/;

function decoded(segment: string): string {
  try {
    return decodeURIComponent(segment);
  } catch {
    return segment;
  }
}

/** The document that an app path without its locale prefix opens, if any. */
export function documentOf(pathname: string): DocumentRef | undefined {
  const match = DOCUMENT_PATH.exec(pathname);
  if (!match?.[1]) return undefined;
  return {
    id: decoded(match[1]),
    letters: match[2] !== undefined,
    letterId: match[3] && decoded(match[3]),
  };
}

/**
 * Whether a move leads to another page of the app. A move between two résumés,
 * or between a résumé and its letters, stays in the editor.
 */
export function isPageMove(from: string, to: string): boolean {
  if (documentOf(from) && documentOf(to)) return false;
  return from !== to;
}

/** Builds the editor address. Every link and redirect into the editor goes through here. */
export function editorHref(id: string): EditorHref {
  return `${WORKSPACE_PATHNAME}/${encodeURIComponent(id)}`;
}

/** Builds the address that leads to the most recent letter of a résumé. */
function lettersHref(resumeId: string): LettersHref {
  return `${editorHref(resumeId)}/letter`;
}

/** Builds the address of one cover letter. */
export function letterHref(letter: {
  id: string;
  resumeId: string;
}): LetterHref {
  return `${lettersHref(letter.resumeId)}/${encodeURIComponent(letter.id)}`;
}
