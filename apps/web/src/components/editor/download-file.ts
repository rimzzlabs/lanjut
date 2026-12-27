import { pipe, S } from "@mobily/ts-belt";

/**
 * Sanitizes a user-typed file name: strips characters illegal in file names and
 * a redundant trailing extension, preserving spaces and case. Falls back to
 * "resume" when nothing usable remains.
 */
export function safeFileName(name: string): string {
  const cleaned = pipe(
    name,
    S.replaceByRe(/\.(pdf|docx|txt|json|ya?ml)$/i, ""),
    S.replaceByRe(/[\\/:*?"<>|]+/g, "-"),
    S.trim,
  );
  return cleaned || "resume";
}

/**
 * Writes `blob` out as `fileName` through an anchor click, so the browser
 * drops the file in its download directory. Resolves true when it starts.
 */
export async function triggerDownload(
  blob: Blob,
  fileName: string,
): Promise<boolean> {
  const url = URL.createObjectURL(blob);
  const anchor = document.createElement("a");
  anchor.href = url;
  anchor.download = fileName;
  anchor.click();
  URL.revokeObjectURL(url);
  return true;
}
