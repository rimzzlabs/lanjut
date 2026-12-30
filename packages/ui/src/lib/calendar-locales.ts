import type { DayPickerLocale } from "react-day-picker";
import { de } from "react-day-picker/locale/de";
import { enUS } from "react-day-picker/locale/en-US";
import { es } from "react-day-picker/locale/es";
import { fr } from "react-day-picker/locale/fr";
import { id } from "react-day-picker/locale/id";
import { ptBR } from "react-day-picker/locale/pt-BR";
import { zhCN } from "react-day-picker/locale/zh-CN";

/** The words and the first day of the week of a calendar, by app language. */
export const CALENDAR_LOCALES = {
  en: enUS,
  id,
  fr,
  es,
  de,
  pt: ptBR,
  zh: zhCN,
} as const satisfies Record<string, DayPickerLocale>;
