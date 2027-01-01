import type { ResolvedLetter } from "@lanjut/resume/letter/resolve-letter";
import { useStore } from "zustand";
import { letterDocumentStore } from "@/lib/store/letter-document";

/** The open letter on the header and the look of its résumé, live. */
export function useOpenLetter<T>(
  select: (letter: ResolvedLetter | null) => T,
): T {
  return useStore(letterDocumentStore, (state) => select(state.open));
}
