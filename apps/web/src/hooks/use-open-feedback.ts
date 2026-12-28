import { useCallback } from "react";
import { type OpenFeedbackOptions, useFeedbackStore } from "@/lib/store";

/** Opens the feedback flow in its sheet. */
export function useOpenFeedback() {
  const openFeedback = useFeedbackStore((state) => state.openFeedback);
  return useCallback(
    (options: OpenFeedbackOptions = {}) => openFeedback(options),
    [openFeedback],
  );
}
