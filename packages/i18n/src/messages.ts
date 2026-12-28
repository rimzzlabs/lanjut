import de from "../messages/de.json";
import en from "../messages/en.json";
import es from "../messages/es.json";
import fr from "../messages/fr.json";
import id from "../messages/id.json";
import pt from "../messages/pt.json";
import zh from "../messages/zh.json";
import type { Locale } from "./routing";

export const MESSAGES: Record<Locale, typeof en> = {
  en,
  id,
  fr,
  es,
  de,
  pt,
  zh,
};
