import { useMemo } from "react";
import { useLocale } from "use-intl";
import { useWorkspaceView } from "@/hooks/use-workspace-view";
import { usePathname } from "@/i18n/navigation";
import {
  pageName,
  resumeDetails,
  webDetails,
} from "@/lib/feedback/feedback-details";
import type {
  FeedbackArea,
  FeedbackDetails,
  WordingLanguage,
} from "@/lib/feedback/feedback-schema";
import { areaForPathname } from "@/lib/github-issue";
import { useResumeStore } from "@/lib/store";
import { useFeedbackLaunch } from "./use-feedback-params";

export interface FeedbackContext {
  area: FeedbackArea;
  details: FeedbackDetails;
}

/**
 * What the app knows when feedback opens inside it: the page, the build and
 * browser, and, in the editor, the open résumé's template, font, and
 * language. Never the résumé's text.
 */
export function useAppFeedbackContext(): FeedbackContext {
  const pathname = usePathname();
  const view = useWorkspaceView();
  const editing = view === "editor";
  // A letter has the look of its résumé.
  const look = view !== "library";
  const locale = useLocale() as WordingLanguage;
  const resume = useResumeStore((state) => state.open);

  return useMemo(
    () => ({
      area: areaForPathname(pathname, editing),
      details: {
        ...webDetails(locale),
        page: pageName(pathname, editing),
        ...(look ? resumeDetails(resume) : {}),
      },
    }),
    [pathname, editing, look, locale, resume],
  );
}

/** What the /feedback page knows: its own browser and the area it was opened with. */
export function usePageFeedbackContext(): FeedbackContext {
  const launch = useFeedbackLaunch();
  const locale = useLocale() as WordingLanguage;

  return useMemo(
    () => ({
      area: launch.area ?? "other",
      details: webDetails(locale),
    }),
    [launch.area, locale],
  );
}
