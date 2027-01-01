import { useEffect, useEffectEvent } from "react";
import { useRouter } from "@/i18n/navigation";
import { lettersLanding } from "@/lib/letter-address";
import type { DocumentRef } from "@/lib/routes";
import { useLetterStore } from "@/lib/store";
import { useResumeLetters } from "./use-resume-letters";

/**
 * `/workspace/<id>/letter` names no letter, so it goes on to the most recent
 * one, or to the résumé. The address belongs to the browser, so this is an
 * effect.
 */
export function useLettersLanding(address: DocumentRef) {
  const { id, letters, letterId } = address;
  const router = useRouter();
  useResumeLetters(id);
  const known = useLetterStore(
    (state) => state.indexStatus === "ready" || state.indexStatus === "error",
  );
  const lands = letters && letterId === undefined && known;
  const land = useEffectEvent((resumeId: string) => {
    const { index } = useLetterStore.getState();
    void router.replace(lettersLanding(index, resumeId));
  });

  useEffect(() => {
    if (lands) land(id);
  }, [lands, id]);
}
