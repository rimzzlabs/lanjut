import { A } from "@mobily/ts-belt";
import { useCallback, useRef } from "react";

const MODIFIER_KEYS = ["Shift", "Control", "Alt", "Meta"];

/**
 * For a text field that uses Tab itself. Escape gives the next Tab or
 * Shift+Tab back to the browser, so the keyboard can always leave the field.
 * Any other key ends that. Give it each key press: it returns true for a Tab
 * that the field must leave alone.
 */
export function useLeaveKey() {
  const leaving = useRef(false);

  return useCallback((event: KeyboardEvent): boolean => {
    if (event.isComposing || A.includes(MODIFIER_KEYS, event.key)) return false;
    const leave = leaving.current;
    leaving.current = event.key === "Escape";
    return leave && event.key === "Tab";
  }, []);
}
