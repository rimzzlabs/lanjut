import { cn } from "@lanjut/ui/lib/utils";
import { LetterLength } from "@/components/letter/editor/letter-length";
import { useDocumentStage } from "@/hooks/use-document-stage";
import { useOpenDocument } from "@/hooks/use-open-document";
import { EditorReadiness } from "./editor-readiness/editor-readiness";

/**
 * The first part of the floating bar: how ready the résumé is, or how many
 * pages the letter has. The bar is centered on its own width, so the readiness
 * of the résumé keeps its room under the length of a letter, out of sight. The
 * bar and its buttons then stay where they are.
 */
export function EditorBarStatus(props: { letterPages: number }) {
  const { kind } = useOpenDocument();
  const loading = useDocumentStage() === "loading";
  const ofLetter = kind === "letter" && !loading;

  return (
    <div className="relative flex items-center">
      <div
        inert={ofLetter}
        className={cn("flex items-center", ofLetter && "invisible")}
      >
        <EditorReadiness />
      </div>
      {ofLetter && (
        <div className="absolute inset-0 flex items-center">
          <LetterLength pages={props.letterPages} />
        </div>
      )}
    </div>
  );
}
