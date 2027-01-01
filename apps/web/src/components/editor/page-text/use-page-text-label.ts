import type { RecipientField } from "@lanjut/resume/letter/letter";
import type { SectionType } from "@lanjut/resume/types";
import { O, S } from "@mobily/ts-belt";
import { useTranslations } from "use-intl";
import { useLinkPlatformName } from "@/hooks/use-link-platform-name";
import type { PageDocument } from "@/lib/page-document";
import {
  entryPlace,
  type PagePart,
  type PageTextAddress,
  type PageTextPlace,
  readPageLink,
} from "@/lib/page-text";
import type { LetterAddress } from "@/lib/page-text-letter";
import { pageTextName, pageTextSubject } from "@/lib/page-text-names";

const JOB_DATES = {
  startDate: "dateRange.startDate",
  endDate: "dateRange.endDate",
} as const;

// The words of the side panel, so one field has one name.
const ENTRY_LABELS = {
  summary: {},
  experience: {
    title: "experience.jobTitle",
    subtitle: "experience.company",
    location: "experience.location",
    context: "experience.companyContext",
    ...JOB_DATES,
  },
  internship: {
    title: "internship.role",
    subtitle: "internship.company",
    location: "internship.location",
    context: "internship.companyContext",
    ...JOB_DATES,
  },
  projects: {
    title: "projects.name",
    subtitle: "projects.role",
    ...JOB_DATES,
  },
  organizations: {
    title: "organizations.role",
    subtitle: "organizations.organization",
    ...JOB_DATES,
  },
  education: {
    title: "education.degree",
    subtitle: "education.institution",
    location: "education.location",
    ...JOB_DATES,
  },
  certifications: {
    title: "certifications.add",
    subtitle: "certifications.issuer",
  },
  skills: { itemName: "skills.add", level: "skills.proficiency" },
  languages: { itemName: "languages.add", level: "languages.proficiency" },
  custom: {
    title: "custom.entryTitle",
    subtitle: "custom.entrySubtitle",
    ...JOB_DATES,
  },
} as const satisfies Record<SectionType, Partial<Record<PagePart, string>>>;

type EntryLabels = Partial<
  Record<
    PagePart,
    {
      [T in SectionType]: (typeof ENTRY_LABELS)[T][keyof (typeof ENTRY_LABELS)[T]];
    }[SectionType]
  >
>;

const HEADER_LABELS = {
  jobTitle: "personal.jobTitle",
  phone: "personal.phone",
  email: "personal.email",
  city: "personal.location",
} as const;

export const RECIPIENT_LABELS = {
  name: "recipientName",
  role: "recipientRole",
  company: "recipientCompany",
  address: "recipientAddress",
} as const satisfies Record<RecipientField, string>;

export interface PageTextWords {
  /** What the text is, such as "Company". */
  kind: string;
  /** What it is and what it belongs to, such as "Company, Senior Engineer". */
  label: string;
}

/** Names a text of the page for a screen reader, in the words of the side panel. */
export function usePageTextWords() {
  const t = useTranslations("editor");
  const tl = useTranslations("letter.fields");
  const platformName = useLinkPlatformName();

  const letterLabel = (address: LetterAddress): string =>
    tl(
      address.kind === "recipient"
        ? RECIPIENT_LABELS[address.field]
        : address.field,
    );

  const bodyLabel = (
    document: PageDocument,
    address: PageTextAddress,
  ): string => {
    if (address.kind === "letter") return letterLabel(address);
    const { kind, subject } = pageTextName(document, address);
    if (kind === "summary") return t("pageText.summary");
    if (kind === "custom") return subject || t("pageText.custom");
    if (S.isEmpty(subject)) return t(`pageText.${kind}`);
    return t(`pageText.${kind}Of`, { subject });
  };

  const kindOf = (
    document: PageDocument,
    place: PageTextPlace,
    address: PageTextAddress,
  ): string => {
    if (address.kind === "name") return t("pageText.fullName");
    if (address.kind === "sectionTitle") return t("pageText.sectionTitle");
    if (address.kind === "link") {
      return O.mapWithDefault(
        readPageLink(document, address.linkId),
        t("richText.link"),
        (link) => platformName(link.platform),
      );
    }
    if (address.kind === "letter" || address.kind === "recipient") {
      return letterLabel(address);
    }
    if (address.kind === "header") {
      return t(HEADER_LABELS[address.field as keyof typeof HEADER_LABELS]);
    }
    const labels: O.Option<EntryLabels> = O.map(
      entryPlace(document, address),
      (found) => ENTRY_LABELS[found.section.type],
    );
    return O.mapWithDefault(labels, "", (all) => {
      const key = all[place.part];
      return key ? t(key) : "";
    });
  };

  return (
    document: PageDocument,
    place: PageTextPlace,
    address: PageTextAddress,
  ): PageTextWords => {
    if (place.part === "body") {
      const label = bodyLabel(document, address);
      return { kind: label, label };
    }
    const kind = kindOf(document, place, address);
    const subject = pageTextSubject(document, address);
    if (S.isEmpty(subject)) return { kind, label: kind };
    return { kind, label: t("pageText.of", { label: kind, subject }) };
  };
}
