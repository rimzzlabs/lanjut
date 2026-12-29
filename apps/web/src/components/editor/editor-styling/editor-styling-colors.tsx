import { COLOR_PARTS } from "@lanjut/resume/colors";
import { A } from "@mobily/ts-belt";
import { useOpenDocument, useOpenState } from "@/hooks/use-open-document";
import { EditorStylingColorRow } from "./editor-styling-color-row";

/** A letter has no section headings. */
const PARTS_OF = {
  resume: COLOR_PARTS,
  letter: A.reject(COLOR_PARTS, (part) => part === "heading"),
};

/** One color row per part: the name, the headings, the rules, the links. */
export function EditorStylingColors() {
  const { kind } = useOpenDocument();
  const hasOpen = useOpenState((state) => state.open !== null);
  if (!hasOpen) return null;
  return (
    <>
      {PARTS_OF[kind].map((part) => (
        <EditorStylingColorRow key={part} part={part} />
      ))}
    </>
  );
}
