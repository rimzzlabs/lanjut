import { A, F, O, pipe } from "@mobily/ts-belt";
import {
  type ComponentType,
  useCallback,
  useLayoutEffect,
  useMemo,
  useRef,
  useState,
} from "react";
import { useOpenDocument } from "@/hooks/use-open-document";
import type { PageDocument } from "@/lib/page-document";
import type { PageTextAddress } from "@/lib/page-text";
import { isEntryBlank, isPrintedEmpty } from "@/lib/page-text-print";
import type { PageFieldPanelProps } from "./page-field-panel";
import type {
  PageTextArrival,
  PageTextMove,
  PageTextPage,
  PageTextRequest,
  PageTextSession,
  PageTextTarget,
  PageTextView,
} from "./page-text-context";
import type { PageTextEditorProps } from "./page-text-editor";
import { usePageTextPress } from "./use-page-text-press";

// TipTap and the popovers load when the pointer or the focus comes to the
// page, never on the editor's first paint.
function loadParts() {
  return import("./page-text-parts").then((module) => module.PAGE_TEXT_PARTS);
}

interface PageParts {
  Session: ComponentType<PageTextEditorProps>;
  Panel: ComponentType<PageFieldPanelProps>;
}

/** Stands for the pages as a whole, for a text that the page stops to show. */
const PAPER = "paper";

function isShown(
  document: PageDocument | null,
  session: PageTextSession,
): boolean {
  if (!document) return false;
  if (!isPrintedEmpty(document, session.address)) return true;
  return session.placeholder !== undefined;
}

/** The texts that a person can reach, in reading order. */
function pageTexts(paper: HTMLElement | null): ReadonlyArray<HTMLElement> {
  if (!paper) return [];
  return Array.from(paper.querySelectorAll<HTMLElement>("[data-page-text]"));
}

function follows(from: HTMLElement, element: HTMLElement): boolean {
  const place = from.compareDocumentPosition(element);
  return (place & Node.DOCUMENT_POSITION_FOLLOWING) !== 0;
}

interface PageField extends PageTextTarget {
  byPointer: boolean;
}

interface UsePageTextParams {
  document: PageDocument;
  editable: boolean;
}

/**
 * The one text of the page that the person edits. Its editor is mounted beside
 * the pages, not in them, so it lives on when its block moves to another page.
 */
export function usePageText(params: UsePageTextParams) {
  const { document: shown, editable } = params;
  const { store } = useOpenDocument();
  const paperRef = useRef<HTMLDivElement>(null);
  // Never used twice, so a late call for a closed text finds no other one.
  const lastId = useRef(0);
  const opensOnFocus = useRef<PageTextArrival | null>(null);
  const tabbedId = useRef<string | null>(null);
  const [blanked, setBlanked] = useState<ReadonlyArray<PageTextAddress>>([]);
  const [parts, setParts] = useState<PageParts | null>(null);
  const [session, setCurrent] = useState<PageTextSession | null>(null);
  const [view, setView] = useState<PageTextView | null>(null);
  const [field, setField] = useState<PageField | null>(null);
  const [restingId, setRestingId] = useState<string | null>(null);
  const [quietId, setQuietId] = useState<string | null>(null);

  if (!editable && session) setCurrent(null);
  if (!editable && field) setField(null);

  // Focus belongs to the browser.
  useLayoutEffect(() => {
    if (restingId === PAPER) paperRef.current?.focus({ preventScroll: true });
  }, [restingId]);

  const step = useCallback((move: PageTextMove): boolean => {
    const { from, direction } = move;
    const others = A.reject(
      pageTexts(paperRef.current),
      (element) => element === from,
    );
    const next =
      direction === 1
        ? A.find(others, (element) => follows(from, element))
        : pipe(
            others,
            A.reject((element) => follows(from, element)),
            A.last,
          );
    return O.mapWithDefault(next, false, (element) => {
      tabbedId.current = element.dataset.pageText ?? null;
      opensOnFocus.current = { range: null, byPointer: false };
      element.focus();
      opensOnFocus.current = null;
      return true;
    });
  }, []);

  const page = useMemo((): PageTextPage | null => {
    if (!editable) return null;
    const start = (request: PageTextRequest) => {
      void prepare(setParts);
      setRestingId(null);
      lastId.current += 1;
      setCurrent({ ...request, sessionId: lastId.current });
    };
    const openField = (target: PageTextTarget, byPointer: boolean) => {
      void prepare(setParts);
      setRestingId(null);
      setField({ ...target, byPointer });
    };
    const live = session && view?.sessionId === session.sessionId;
    return {
      document: shown,
      open: live ? { id: session.id, view } : null,
      fieldId: field?.id ?? null,
      restingId,
      quietId: field?.byPointer ? field.id : quietId,
      opensOnFocus,
      step,
      tabbedId,
      start,
      openField,
      endRest: () => {
        setRestingId(null);
        setQuietId(null);
      },
    };
  }, [editable, shown, session, view, field, restingId, quietId, step]);

  const press = usePageTextPress({
    editable,
    isPicking: field !== null,
    opensOnFocus,
  });

  /** Closes the text. A late call for a text that is closed already does nothing. */
  const end = (ended: PageTextSession, reason: "leave" | "escape") => {
    setCurrent((current) =>
      current?.sessionId === ended.sessionId ? null : current,
    );
    const { open } = store.getState();
    // An entry that the person just emptied keeps its place on the screen.
    if (open && isEntryBlank(open, ended.address)) {
      setBlanked(A.append(ended.address));
    }
    if (reason !== "escape") return;
    setRestingId(isShown(open, ended) ? ended.id : PAPER);
    setQuietId(ended.byPointer ? ended.id : null);
  };

  const find = (id: string): HTMLElement | null =>
    O.toNullable(
      A.find(
        pageTexts(paperRef.current),
        (element) => element.dataset.pageText === id,
      ),
    );

  return {
    page,
    blanked,
    session,
    field,
    parts,
    paperRef,
    press,
    setView,
    end,
    step,
    find,
    closeField: () => {
      setQuietId(field?.byPointer ? field.id : null);
      setField(null);
    },
    prepare: () => void prepare(setParts),
  };
}

/** Without the editor (offline, before its first load), the text stays printed. */
function prepare(setParts: (parts: PageParts) => void): Promise<void> {
  return loadParts().then(setParts).catch(F.ignore);
}
