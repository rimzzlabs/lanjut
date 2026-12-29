import type { Resume } from "@lanjut/resume";
import { F, O } from "@mobily/ts-belt";
import {
  type ComponentType,
  useLayoutEffect,
  useMemo,
  useRef,
  useState,
} from "react";
import { isTextEmpty, readPageText } from "@/lib/page-text";
import { useResumeStore } from "@/lib/store";
import type {
  PageTextPage,
  PageTextRequest,
  PageTextSession,
  PageTextView,
} from "./page-text-context";
import type { PageTextEditorProps } from "./page-text-editor";

// TipTap loads when the pointer or the focus comes to the page, never on the
// editor's first paint.
function loadEditor() {
  return import("./page-text-editor");
}

/** Stands for the pages as a whole, for a text that the page stops to show. */
const PAPER = "paper";

function isShown(session: PageTextSession): boolean {
  const { open } = useResumeStore.getState();
  if (!open) return false;
  return O.mapWithDefault(
    readPageText(open, session.address),
    false,
    (value) => !isTextEmpty(value),
  );
}

interface UsePageTextParams {
  resume: Resume;
  editable: boolean;
}

/**
 * The one text of the page that the person edits. Its editor is mounted beside
 * the pages, not in them, so it lives on when its block moves to another page.
 */
export function usePageText(params: UsePageTextParams) {
  const { resume, editable } = params;
  const paperRef = useRef<HTMLDivElement>(null);
  // Never used twice, so a late call for a closed text finds no other one.
  const lastId = useRef(0);
  const [Session, setSession] =
    useState<ComponentType<PageTextEditorProps> | null>(null);
  const [session, setCurrent] = useState<PageTextSession | null>(null);
  const [view, setView] = useState<PageTextView | null>(null);
  const [restingId, setRestingId] = useState<string | null>(null);

  if (!editable && session) setCurrent(null);

  // Focus belongs to the browser.
  useLayoutEffect(() => {
    if (restingId === PAPER) paperRef.current?.focus({ preventScroll: true });
  }, [restingId]);

  const page = useMemo((): PageTextPage | null => {
    if (!editable) return null;
    const start = (request: PageTextRequest) => {
      void prepare(setSession);
      setRestingId(null);
      lastId.current += 1;
      setCurrent({ ...request, id: lastId.current });
    };
    const live = session && view?.sessionId === session.id;
    return {
      resume,
      open: live ? { blockId: session.blockId, view } : null,
      restingId,
      start,
      endRest: () => setRestingId(null),
    };
  }, [editable, resume, session, view, restingId]);

  /** Closes the text. A late call for a text that is closed already does nothing. */
  const end = (ended: PageTextSession, reason: "leave" | "escape") => {
    setCurrent((current) => (current?.id === ended.id ? null : current));
    if (reason === "escape") {
      setRestingId(isShown(ended) ? ended.blockId : PAPER);
    }
  };

  return {
    page,
    session,
    Session,
    paperRef,
    setView,
    end,
    prepare: () => void prepare(setSession),
  };
}

type SetSession = (
  next: () => ComponentType<PageTextEditorProps> | null,
) => void;

/** Without the editor (offline, before its first load), the text stays printed. */
function prepare(setSession: SetSession): Promise<void> {
  return loadEditor()
    .then((module) => setSession(() => module.PageTextEditor))
    .catch(F.ignore);
}
