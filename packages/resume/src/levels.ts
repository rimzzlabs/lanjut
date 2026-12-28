import { A, D, O, pipe, S } from "@mobily/ts-belt";
import type { ResumeLanguage } from "./types";

export const SKILL_LEVELS = [
  "Beginner",
  "Intermediate",
  "Advanced",
  "Expert",
] as const;

export const LANGUAGE_LEVELS = [
  "Native",
  "Fluent",
  "Professional",
  "Conversational",
  "Basic",
] as const;

export type LevelSectionType = "skills" | "languages";

/**
 * A level is stored as its English menu value, as a date is stored in one
 * form. The document's language picks the printed word.
 */
const LEVEL_LABELS: Record<
  LevelSectionType,
  Record<ResumeLanguage, Record<string, string>>
> = {
  skills: {
    en: {},
    id: {
      Beginner: "Pemula",
      Intermediate: "Menengah",
      Advanced: "Mahir",
      Expert: "Ahli",
    },
    fr: {
      Beginner: "Débutant",
      Intermediate: "Intermédiaire",
      Advanced: "Avancé",
      Expert: "Expert",
    },
    es: {
      Beginner: "Principiante",
      Intermediate: "Intermedio",
      Advanced: "Avanzado",
      Expert: "Experto",
    },
    de: {
      Beginner: "Anfänger",
      Intermediate: "Fortgeschritten",
      Advanced: "Erfahren",
      Expert: "Experte",
    },
    pt: {
      Beginner: "Iniciante",
      Intermediate: "Intermediário",
      Advanced: "Avançado",
      Expert: "Especialista",
    },
    zh: {
      Beginner: "了解",
      Intermediate: "熟悉",
      Advanced: "熟练",
      Expert: "精通",
    },
  },
  languages: {
    en: {},
    id: {
      Native: "Penutur asli",
      Fluent: "Fasih",
      Professional: "Profesional",
      Conversational: "Percakapan",
      Basic: "Dasar",
    },
    fr: {
      Native: "Langue maternelle",
      Fluent: "Courant",
      Professional: "Professionnel",
      Conversational: "Intermédiaire",
      Basic: "Notions",
    },
    es: {
      Native: "Nativo",
      Fluent: "Fluido",
      Professional: "Profesional",
      Conversational: "Conversacional",
      Basic: "Básico",
    },
    de: {
      Native: "Muttersprache",
      Fluent: "Fließend",
      Professional: "Verhandlungssicher",
      Conversational: "Gut",
      Basic: "Grundlagen",
    },
    pt: {
      Native: "Nativo",
      Fluent: "Fluente",
      Professional: "Profissional",
      Conversational: "Conversação",
      Basic: "Básico",
    },
    zh: {
      Native: "母语",
      Fluent: "流利",
      Professional: "工作熟练",
      Conversational: "日常交流",
      Basic: "基础",
    },
  },
};

/** The printed word for a stored level. A level typed by hand stays as is. */
export function levelLabel(
  type: LevelSectionType,
  language: ResumeLanguage,
  value: string,
): string {
  return O.getWithDefault(D.get(LEVEL_LABELS[type][language], value), value);
}

/** Lower case without accents, so "Avancé" and "avance" compare equal. */
export function foldLevel(text: string): string {
  return pipe(
    text.normalize("NFD"),
    S.replaceByRe(/\p{M}/gu, ""),
    S.toLowerCase,
  );
}

function labelPairs(
  type: LevelSectionType,
): ReadonlyArray<readonly [string, string]> {
  return pipe(
    D.values(LEVEL_LABELS[type]),
    A.flatMap((labels) => D.toPairs(labels)),
  );
}

/**
 * The stored level for a printed word in any document language, so an
 * imported French or Indonesian PDF gets the menu values back.
 */
export function levelValue(type: LevelSectionType, label: string): string {
  const folded = foldLevel(label);
  return pipe(
    labelPairs(type),
    A.find(([, printed]) => foldLevel(printed) === folded),
    O.mapWithDefault(label, ([value]) => value),
  );
}

/** Every printed word of more than one word, with its stored level. */
export function phraseLevels(
  type: LevelSectionType,
): ReadonlyArray<readonly [string, string]> {
  return A.filter(labelPairs(type), ([, printed]) => S.includes(printed, " "));
}

/** Every one-word printed level, folded, for the importer's word list. */
export const PRINTED_LEVEL_WORDS: ReadonlyArray<string> = pipe(
  ["skills", "languages"] as const,
  A.flatMap((type) => labelPairs(type)),
  A.map(([, printed]) => printed),
  A.reject((printed) => S.includes(printed, " ")),
  A.map(foldLevel),
);
