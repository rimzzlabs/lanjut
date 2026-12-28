import { A, D, O, pipe, S } from "@mobily/ts-belt";

// The pages that have a Markdown copy. The home page answers with llms.txt,
// the site's own summary in Markdown.
const MARKDOWN_TWINS: Record<string, string> = {
  "/": "/llms.txt",
  "/changelog": "/changelog.md",
  "/id/changelog": "/id/changelog.md",
  "/fr/changelog": "/fr/changelog.md",
  "/es/changelog": "/es/changelog.md",
  "/de/changelog": "/de/changelog.md",
  "/pt/changelog": "/pt/changelog.md",
  "/zh/changelog": "/zh/changelog.md",
};

export function markdownTwin(pathname: string): O.Option<string> {
  return D.get(MARKDOWN_TWINS, pathname);
}

function quality(params: ReadonlyArray<string>): number {
  return pipe(
    A.find(params, (param) => pipe(param, S.trim, S.startsWith("q="))),
    O.mapWithDefault(1, (found) =>
      Number(pipe(found, S.trim, S.sliceToEnd(2))),
    ),
  );
}

/** True when the request accepts Markdown at least as much as HTML. */
export function wantsMarkdown(request: Request): boolean {
  const ranges = pipe(
    request.headers.get("accept") ?? "",
    S.split(","),
    A.map((part) => {
      const [type, ...params] = pipe(part, S.trim, S.split(";"));
      return { type: pipe(type, S.trim, S.toLowerCase), q: quality(params) };
    }),
  );
  const markdown = pipe(
    A.find(ranges, (range) => range.type === "text/markdown"),
    O.mapWithDefault(0, (range) => range.q),
  );
  const html = pipe(
    A.find(ranges, (range) => range.type === "text/html"),
    O.mapWithDefault(0, (range) => range.q),
  );
  return markdown > 0 && markdown >= html;
}

export async function serveMarkdown(
  request: Request,
  twin: string,
  assets: { fetch(request: Request): Promise<Response> },
): Promise<Response> {
  const source = await assets.fetch(
    new Request(new URL(twin, request.url), request),
  );
  if (!source.ok) return source;
  const response = new Response(source.body, source);
  response.headers.set("Content-Type", "text/markdown; charset=utf-8");
  response.headers.set("Vary", "Accept");
  return response;
}

/** An HTML page with a Markdown copy varies on Accept, so caches keep both. */
export function variesOnAccept(response: Response): Response {
  const copy = new Response(response.body, response);
  copy.headers.append("Vary", "Accept");
  return copy;
}
