import { A, D, G, pipe } from "@mobily/ts-belt";
import {
  LEGACY_LINK_KEYS,
  type LegacyLinksMove,
  moveLegacyLinks,
} from "./header-links";
import type { ResumeDoc } from "./migrations-shared";
import type { Header } from "./types";

function isHeaderShape(value: unknown): value is Header {
  if (!G.isObject(value) || G.isArray(value)) return false;
  const fields = (value as { fields?: unknown }).fields;
  return G.isObject(fields) && !G.isArray(fields);
}

/** The old labels move to the links their fields became. */
function movedLabels(labels: unknown, ids: LegacyLinksMove["ids"]): unknown {
  if (!G.isObject(labels) || G.isArray(labels)) return labels;
  const record = labels as Record<string, unknown>;
  const kept = A.reduce(LEGACY_LINK_KEYS, record, (acc, key) =>
    D.deleteKey(acc, key),
  );
  return pipe(
    LEGACY_LINK_KEYS,
    A.reduce(kept, (acc, key) => {
      const id = ids[key];
      if (id === undefined || record[key] === undefined) return acc;
      return D.set(acc, id, record[key]);
    }),
  );
}

/**
 * v27→v28: the header's Website, LinkedIn, and Link fields become the link
 * list, each with the platform its address names, and their contact labels
 * follow them. A header of another shape stays as it was.
 */
export function migrateV27toV28(doc: ResumeDoc): ResumeDoc {
  const next = structuredClone(doc);
  if (!isHeaderShape(next.header)) return next;
  const move = moveLegacyLinks(next.header);
  if (move.header === next.header) return next;
  return {
    ...next,
    header: move.header,
    contactLabels: movedLabels(next.contactLabels, move.ids),
  };
}
