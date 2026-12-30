import { useEffect } from "react";
import { MEDIA_XL } from "@/hooks/use-media-query";
import { LETTER_START_ID } from "@/lib/letter-start";
import { useEditorChromeStore } from "@/lib/store";

/**
 * Puts the focus in the first field of a letter that the person just made, once
 * it is on screen. Below xl that field is in the edit sheet, which opens and
 * takes the focus there (`takeJumpField`). The focus belongs to the browser.
 */
export function useLetterStart(letterId: string | undefined, ready: boolean) {
  useEffect(() => {
    const chrome = useEditorChromeStore.getState();
    if (!ready || !letterId || chrome.newLetterId !== letterId) return;
    if (!window.matchMedia(MEDIA_XL).matches) {
      chrome.setSheetOpen(true);
      return;
    }
    chrome.setNewLetterId(null);
    document.getElementById(LETTER_START_ID)?.focus();
  }, [letterId, ready]);
}
