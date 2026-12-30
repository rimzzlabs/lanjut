import type { ReadinessTarget } from "@lanjut/resume/readiness";
import { MEDIA_XL } from "@/hooks/use-media-query";
import { LETTER_START_ID } from "@/lib/letter-start";
import { runAfterCodeGuard, useEditorChromeStore } from "@/lib/store";
import { sectionAnchorId } from "../editor-sections/section-anchor";

const FOCUSABLE = "input, textarea, [contenteditable='true']";

/**
 * Opens the section a check points at, on the Content tab (or the Styling
 * tab for a "styling" target), and scrolls it
 * into view. Below xl the tab lives in the edit sheet, so the sheet opens
 * too and focuses the field itself (`takeJumpField`). The section's form
 * renders after this update, so the scroll waits a frame. From the code mode
 * it goes to the forms first, where the field is.
 */
export function openCheckTarget(target: ReadinessTarget) {
  runAfterCodeGuard(() => showCheckTarget(target));
}

function showCheckTarget(target: ReadinessTarget) {
  const chrome = useEditorChromeStore.getState();
  chrome.setMode("form");
  if (target.section === "styling") {
    chrome.setActiveTab("styling");
  } else {
    chrome.setActiveTab("content");
    chrome.setOpenSections([target.section]);
  }
  if (!window.matchMedia(MEDIA_XL).matches) {
    chrome.setJumpTarget(target);
    chrome.setSheetOpen(true);
  }
  requestAnimationFrame(() => {
    document
      .getElementById(sectionAnchorId(target.section))
      ?.scrollIntoView({ block: "start" });
  });
}

/** The field a check points at, or the section's first field. */
export function findCheckField(target: ReadinessTarget): HTMLElement | null {
  const item = document.getElementById(sectionAnchorId(target.section));
  if (!item) return null;
  const field = target.field
    ? item.querySelector<HTMLElement>(`#${target.field}`)
    : null;
  return field ?? item.querySelector<HTMLElement>(FOCUSABLE);
}

/**
 * The edit sheet's first focus: the first field of a new letter, or the field a
 * check sent the person to, once. The Edit button gives the sheet's default.
 */
export function takeJumpField(): HTMLElement | true {
  const chrome = useEditorChromeStore.getState();
  if (chrome.newLetterId !== null) {
    chrome.setNewLetterId(null);
    return document.getElementById(LETTER_START_ID) ?? true;
  }
  const target = chrome.jumpTarget;
  if (target === null) return true;
  chrome.setJumpTarget(null);
  return findCheckField(target) ?? true;
}
