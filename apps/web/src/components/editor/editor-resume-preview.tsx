import { resolveTemplateId } from "@lanjut/resume/templates";
import { AnimatePresence, motion } from "motion/react";
import {
  type PropsWithChildren,
  type ReactNode,
  useLayoutEffect,
  useMemo,
  useRef,
  useState,
} from "react";
import { useDocumentStage } from "@/hooks/use-document-stage";
import { useReducedMotionPreference } from "@/hooks/use-reduced-motion-preference";
import { useResumeStore } from "@/lib/store";
import { EditorPreviewSkeleton } from "./editor-preview-skeleton";
import { ResumeDocument } from "./resume-document";
import { resumeToPreview } from "./resume-to-preview";

const FADE_FROM = { opacity: 0 };
const ENTER_FROM = { opacity: 0, y: 32 };

/**
 * The paper preview, driven by the open résumé in the store. `EditorPanels`
 * owns loading the document (`useEditorResume`), so this only reads `open` and
 * projects it through the `resumeToPreview` adapter into the résumé's template.
 *
 * The first résumé enters with a rise. After that the paper stays on the desk:
 * another résumé takes its place in one frame, and in-place edits never
 * remount it.
 */
export function EditorResumePreview() {
  const open = useResumeStore((state) => state.open);
  const loading = useDocumentStage() === "loading";
  const preview = useMemo(() => (open ? resumeToPreview(open) : null), [open]);
  const [entered, setEntered] = useState(false);

  return (
    <AnimatePresence mode="wait">
      {loading && (
        <PreviewFade key="skeleton">
          <EditorPreviewSkeleton />
        </PreviewFade>
      )}
      {!loading && (
        <PreviewEnter
          key="paper"
          first={!entered}
          onEntered={() => setEntered(true)}
        >
          {open && preview && (
            <PreviewPaper key={open.id}>
              <div data-template={resolveTemplateId(open.templateId)}>
                <ResumeDocument
                  resume={preview}
                  template={resolveTemplateId(open.templateId)}
                />
              </div>
            </PreviewPaper>
          )}
        </PreviewEnter>
      )}
    </AnimatePresence>
  );
}

interface PreviewEnterProps {
  /** The first résumé of this visit. A later one, after a slow load, only fades. */
  first: boolean;
  onEntered: () => void;
  children: ReactNode;
}

/**
 * The first résumé rises as a blank sheet (`ResumePage`'s paper style), and its
 * text fades in once the sheet has settled. The blank sheet stays under the
 * pages, so the desk is never empty between two résumés.
 */
function PreviewEnter(props: PreviewEnterProps) {
  const reduceMotion = useReducedMotionPreference();
  const rises = props.first && !reduceMotion;

  return (
    <motion.div
      className="relative"
      initial={rises ? ENTER_FROM : FADE_FROM}
      animate={{ opacity: 1, y: 0 }}
      exit={{ opacity: 0, transition: { duration: 0.12, ease: "easeIn" } }}
      transition={{
        type: "spring",
        stiffness: 320,
        damping: 30,
        mass: 0.9,
        opacity: { duration: 0.25, ease: "easeOut" },
      }}
    >
      <div
        aria-hidden
        data-slot="paper-sheet"
        className="absolute inset-x-0 top-0 mx-auto aspect-210/297 w-full max-w-198.5 rounded border bg-white shadow-sm"
      />
      <motion.div
        className="relative"
        initial={props.first && FADE_FROM}
        animate={{ opacity: 1 }}
        transition={{ delay: 0.2, duration: 0.4, ease: "easeOut" }}
        onAnimationComplete={props.onEntered}
      >
        {props.children}
      </motion.div>
    </motion.div>
  );
}

/** The pages of one résumé. Each one starts at its top. */
function PreviewPaper(props: PropsWithChildren) {
  const ref = useRef<HTMLDivElement>(null);

  // The scroll position belongs to the browser.
  useLayoutEffect(() => {
    ref.current
      ?.closest('[data-slot="scroll-area-viewport"]')
      ?.scrollTo({ top: 0, behavior: "instant" });
  }, []);

  return <div ref={ref}>{props.children}</div>;
}

function PreviewFade(props: { children: ReactNode }) {
  return (
    <motion.div
      initial={{ opacity: 0 }}
      animate={{ opacity: 1 }}
      exit={{ opacity: 0 }}
      transition={{ duration: 0.15, ease: "easeOut" }}
    >
      {props.children}
    </motion.div>
  );
}
