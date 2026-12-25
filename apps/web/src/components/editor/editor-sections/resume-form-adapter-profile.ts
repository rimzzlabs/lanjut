import {
  emptyRichTextValue,
  updateSectionById,
  updateSections,
} from "@lanjut/resume";
import {
  type ContactLabels,
  EMAIL_LABEL_KEY,
} from "@lanjut/resume/contact-labels";
import type { Entry, HeaderLink, Resume } from "@lanjut/resume/types";
import { A, D, F, O, pipe } from "@mobily/ts-belt";
import type { JSONContent } from "@tiptap/core";
import { nanoid } from "nanoid";
import {
  cityStateValue,
  plain,
  plainValue,
  rich,
  richValue,
  sectionOfType,
} from "./resume-form-adapter-shared";

export interface PersonalFormValues {
  firstName: string;
  lastName: string;
  jobTitle: string;
  email: string;
  phone: string;
  /** Mutable for react-hook-form; the résumé keeps a ReadonlyArray. */
  links: HeaderLink[];
  city: string;
  country: string;
}

export interface SummaryFormValues {
  summary: JSONContent;
}

// --- Personal (header + summary section) -----------------------------------

export function toPersonalValues(resume: Resume): PersonalFormValues {
  const fields = resume.header.fields;
  return {
    firstName: plainValue(fields.firstName),
    lastName: plainValue(fields.lastName),
    jobTitle: plainValue(fields.jobTitle),
    email: plainValue(fields.email),
    phone: plainValue(fields.phone),
    links: F.toMutable(resume.header.links ?? []),
    city: cityStateValue(fields),
    country: plainValue(fields.country),
  };
}

/**
 * A removed link takes its contact label with it, so no label waits for an
 * id that is gone.
 */
export function labelsOfLinks(
  labels: ContactLabels | undefined,
  links: ReadonlyArray<HeaderLink>,
): ContactLabels | undefined {
  if (labels === undefined) return undefined;
  const kept = D.selectKeys(
    labels,
    A.concat(
      [EMAIL_LABEL_KEY],
      A.map(links, (link) => link.id),
    ),
  );
  return D.isEmpty(kept) ? undefined : kept;
}

export function applyPersonalValues(
  resume: Resume,
  values: PersonalFormValues,
): Resume {
  return {
    ...resume,
    contactLabels: labelsOfLinks(resume.contactLabels, values.links),
    header: {
      ...resume.header,
      links: values.links,
      fields: {
        ...resume.header.fields,
        firstName: plain(values.firstName),
        lastName: plain(values.lastName),
        jobTitle: plain(values.jobTitle),
        email: plain(values.email),
        phone: plain(values.phone),
        city: plain(values.city),
        province: plain(""),
        country: plain(values.country),
      },
    },
  };
}

// --- Summary (singleton section, single rich-text body) --------------------

export function toSummaryValues(resume: Resume): SummaryFormValues {
  const summary = pipe(
    sectionOfType(resume, "summary"),
    O.flatMap((section) => A.head(section.entries)),
    O.mapWithDefault(emptyRichTextValue(), (entry) =>
      richValue(entry.fields.body),
    ),
  );
  return { summary };
}

export function applySummaryValues(
  resume: Resume,
  values: SummaryFormValues,
): Resume {
  const section = sectionOfType(resume, "summary");
  if (O.isNone(section)) return resume;
  const body = rich(values.summary);
  const entries = O.match(
    A.head(section.entries),
    (entry) =>
      A.replaceAt(section.entries, 0, {
        ...entry,
        fields: { ...entry.fields, body },
      }),
    (): ReadonlyArray<Entry> => [{ id: nanoid(), fields: { body } }],
  );
  return updateSections(
    resume,
    updateSectionById(section.id, (current) => ({ ...current, entries })),
  );
}
