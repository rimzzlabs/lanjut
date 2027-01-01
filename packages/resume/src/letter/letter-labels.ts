import { S } from "@mobily/ts-belt";
import type { ResumeLanguage } from "../types";

interface LetterLabels {
  /** The locale that writes the date. */
  locale: string;
  /** What the document is called, for its file name. */
  document: string;
  greeting: string;
  closing: string;
  /** The subject line of a letter for one job. */
  subject: (role: string) => string;
  /**
   * What each paragraph is for: why this job, what proves it, what comes
   * next. They show on the screen only, and no export reads them.
   */
  hints: readonly [string, string, string];
}

/** The fixed words of a letter, in the letter's own language. */
export const LETTER_LABELS: Record<ResumeLanguage, LetterLabels> = {
  en: {
    locale: "en-US",
    document: "Cover Letter",
    greeting: "Dear Hiring Manager,",
    closing: "Sincerely,",
    subject: (role) => `Application for ${role}`,
    hints: [
      "Why this job: what interests you about the role and the company.",
      "What proves you can do it: one or two results that fit the posting.",
      "What comes next: when you can talk, and how to reach you.",
    ],
  },
  id: {
    locale: "id-ID",
    document: "Surat Lamaran",
    greeting: "Yth. Tim Rekrutmen,",
    closing: "Hormat saya,",
    subject: (role) => `Lamaran untuk posisi ${role}`,
    hints: [
      "Kenapa pekerjaan ini: apa yang menarik dari posisi dan perusahaannya.",
      "Apa buktinya kamu mampu: satu atau dua hasil kerja yang cocok dengan lowongan.",
      "Langkah berikutnya: kapan kamu bisa dihubungi, dan lewat apa.",
    ],
  },
  fr: {
    locale: "fr-FR",
    document: "Lettre de motivation",
    greeting: "Madame, Monsieur,",
    closing: "Cordialement,",
    subject: (role) => `Candidature au poste de ${role}`,
    hints: [
      "Pourquoi ce poste : ce qui vous intéresse dans le poste et l’entreprise.",
      "Ce qui le prouve : un ou deux résultats en lien avec l’annonce.",
      "La suite : vos disponibilités pour un échange et comment vous joindre.",
    ],
  },
  es: {
    locale: "es-ES",
    document: "Carta de presentación",
    greeting: "Estimado equipo de selección:",
    closing: "Atentamente,",
    subject: (role) => `Candidatura para el puesto de ${role}`,
    hints: [
      "Por qué este trabajo: qué te interesa del puesto y de la empresa.",
      "Qué lo demuestra: uno o dos resultados que encajen con la oferta.",
      "Qué sigue: cuándo puedes hablar y cómo contactarte.",
    ],
  },
  de: {
    locale: "de-DE",
    document: "Anschreiben",
    greeting: "Sehr geehrte Damen und Herren,",
    closing: "Mit freundlichen Grüßen",
    subject: (role) => `Bewerbung als ${role}`,
    hints: [
      "Warum diese Stelle: was dich an der Aufgabe und am Unternehmen interessiert.",
      "Was dafür spricht: ein oder zwei Ergebnisse, die zur Ausschreibung passen.",
      "Wie es weitergeht: wann du Zeit für ein Gespräch hast und wie man dich erreicht.",
    ],
  },
  pt: {
    locale: "pt-BR",
    document: "Carta de apresentação",
    greeting: "Prezada equipe de recrutamento,",
    closing: "Atenciosamente,",
    subject: (role) => `Candidatura à vaga de ${role}`,
    hints: [
      "Por que esta vaga: o que interessa você no cargo e na empresa.",
      "O que comprova: um ou dois resultados que combinam com a vaga.",
      "Próximo passo: quando você pode conversar e como falar com você.",
    ],
  },
  zh: {
    locale: "zh-CN",
    document: "求职信",
    greeting: "尊敬的招聘负责人：",
    closing: "此致敬礼",
    subject: (role) => `应聘：${role}`,
    hints: [
      "为什么选择这份工作：这个职位和公司吸引你的地方。",
      "你能胜任的依据：一两项与招聘要求相符的成果。",
      "下一步：你方便沟通的时间和联系方式。",
    ],
  },
};

const ISO_DAY = /^(\d{4})-(\d{2})-(\d{2})$/;

/** A day in the time zone of the device, as a letter stores it. */
export function isoDay(date: Date): string {
  const pad = (value: number, size: number) =>
    String(value).padStart(size, "0");
  return `${pad(date.getFullYear(), 4)}-${pad(date.getMonth() + 1, 2)}-${pad(date.getDate(), 2)}`;
}

/** Midnight UTC of a stored day, or null for a text that is no real day. */
export function parseIsoDay(value: string): Date | null {
  if (!ISO_DAY.test(value)) return null;
  const date = new Date(`${value}T00:00:00Z`);
  // "2026-02-31" is a day that a browser moves to March.
  const isReal =
    !Number.isNaN(date.getTime()) && S.startsWith(date.toISOString(), value);
  return isReal ? date : null;
}

/** The date as the letter prints it. Empty when the letter has none. */
export function letterDate(language: ResumeLanguage, value: string): string {
  const date = parseIsoDay(value);
  if (!date) return "";
  const text = new Intl.DateTimeFormat(LETTER_LABELS[language].locale, {
    dateStyle: "long",
    timeZone: "UTC",
  }).format(date);
  // French writes the first of a month as an ordinal.
  return language === "fr" ? S.replaceByRe(text, /^1 /, "1er ") : text;
}
