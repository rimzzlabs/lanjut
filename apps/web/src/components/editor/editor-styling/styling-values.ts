import type { ColorPart } from "@lanjut/resume/colors";
import { D, S } from "@mobily/ts-belt";
import type { PageDocument } from "@/lib/page-document";

/** The document without these settings, so its template gives them again. */
export function withoutKeys<T extends PageDocument>(
  document: T,
  keys: ReadonlyArray<string>,
): T {
  return D.deleteKeys(document, keys as ReadonlyArray<keyof T>) as unknown as T;
}

function withRecord<T extends PageDocument>(
  document: T,
  key: "colors" | "contactLabels",
  next: object,
): T {
  if (D.isEmpty(next)) return withoutKeys(document, [key]);
  return { ...document, [key]: next };
}

/** Sets one part's color, or gives it back to the template with `undefined`. */
export function withColor<T extends PageDocument>(
  document: T,
  part: ColorPart,
  hex: string | undefined,
): T {
  const colors = document.colors ?? {};
  if (hex === undefined) {
    return withRecord(document, "colors", D.deleteKey(colors, part));
  }
  return withRecord(document, "colors", D.set(colors, part, hex));
}

/** Sets one contact's label. An empty label shows the address again. */
export function withContactLabel<T extends PageDocument>(
  document: T,
  key: string,
  label: string,
): T {
  const labels = document.contactLabels ?? {};
  if (S.isEmpty(S.trim(label))) {
    return withRecord(document, "contactLabels", D.deleteKey(labels, key));
  }
  return withRecord(document, "contactLabels", D.set(labels, key, label));
}
