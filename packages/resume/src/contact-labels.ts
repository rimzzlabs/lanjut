import { A, D, G, pipe, S } from "@mobily/ts-belt";
import { headerLinks } from "./header-links";
import type { Header } from "./types";

/** The key of the email's label. Each header link's label is keyed by its id. */
export const EMAIL_LABEL_KEY = "email";

/**
 * Text shown in place of a contact's address, such as "LinkedIn", keyed by
 * `email` or by a header link's id. The link still opens the full address,
 * and the plain text export prints it.
 */
export type ContactLabels = Readonly<Record<string, string>>;

export const CONTACT_LABEL_MAX = 40;

export function isContactLabel(value: unknown): value is string {
  return (
    G.isString(value) &&
    !S.isEmpty(S.trim(value)) &&
    S.length(value) <= CONTACT_LABEL_MAX
  );
}

/** The keys a label can have on this header: the email, then each link. */
export function contactLabelKeys(header: Header): ReadonlyArray<string> {
  return A.concat(
    [EMAIL_LABEL_KEY],
    A.map(headerLinks(header), (link) => link.id),
  );
}

/**
 * The labels that are usable, from a value of unknown shape. A label of a
 * link that the header no longer holds is left out.
 */
export function usableContactLabels(
  value: unknown,
  header: Header,
): ContactLabels {
  if (!G.isObject(value) || G.isArray(value)) return {};
  const record = value as Record<string, unknown>;
  return pipe(
    contactLabelKeys(header),
    A.filter((key) => isContactLabel(record[key])),
    A.map((key) => [key, S.trim(record[key] as string)] as const),
    D.fromPairs,
  );
}
