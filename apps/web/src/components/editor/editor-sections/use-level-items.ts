import {
  LANGUAGE_LEVELS,
  type LevelSectionType,
  levelLabel,
  SKILL_LEVELS,
} from "@lanjut/resume/levels";
import { A } from "@mobily/ts-belt";
import { useResumeStore } from "@/lib/store";

const LEVELS: Record<LevelSectionType, ReadonlyArray<string>> = {
  skills: SKILL_LEVELS,
  languages: LANGUAGE_LEVELS,
};

export interface LevelItem {
  value: string;
  label: string;
}

/** The level menu, each value named as the résumé prints it. */
export function useLevelItems(
  type: LevelSectionType,
): ReadonlyArray<LevelItem> {
  const language = useResumeStore((state) => state.open?.language ?? "en");
  return A.map(LEVELS[type], (value) => ({
    value,
    label: levelLabel(type, language, value),
  }));
}
