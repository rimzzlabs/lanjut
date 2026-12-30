import type { CoverLetter } from "@lanjut/resume/letter/letter";
import {
  letterContent,
  type ResolvedLetter,
  resolveLetter,
} from "@lanjut/resume/letter/resolve-letter";
import type { Resume } from "@lanjut/resume/types";
import { isEditFrozen } from "../edit-lock";
import { withPageText } from "../page-text";
import { letterShownSince } from "../shown-letter";
import { type StepKind, stepOwner } from "../undo-history";
import { markLetterHistory, useLetterStore } from "./letter-store";
import type { OpenDocument, OpenDocumentState } from "./open-document";
import type { PageTextEdit } from "./page-text-store";
import { markUndoHistory, useResumeStore } from "./resume-store";
import type { OpenStatus } from "./resume-store-state";

interface LetterDocumentState extends OpenDocumentState {
  open: ResolvedLetter | null;
}

interface Resolved {
  letter: CoverLetter;
  resume: Resume;
  document: ResolvedLetter;
}

// The letter as it prints, made again only when one of its two parts changed.
let last: Resolved | null = null;

function resolved(): ResolvedLetter | null {
  const letter = useLetterStore.getState().open;
  const resume = useResumeStore.getState().open;
  if (!letter || !resume || resume.id !== letter.resumeId) return null;
  if (last?.letter !== letter || last.resume !== resume) {
    last = { letter, resume, document: resolveLetter(letter, resume) };
  }
  return last.document;
}

/** A letter shows once its résumé is there too, and never without it. */
function openStatus(): OpenStatus {
  const resume = useResumeStore.getState().openStatus;
  const letter = useLetterStore.getState().openStatus;
  if (resume === "missing" || letter === "missing") return "missing";
  if (resume === "loading") return "loading";
  return letter;
}

/**
 * The person can change the look of the résumé beside its letter. Undo and redo
 * then cover both, but no edit of the résumé from before the letter showed.
 */
function ownerOf(kind: StepKind) {
  const { open } = useLetterStore.getState();
  return stepOwner(kind, {
    own: markLetterHistory(),
    other: markUndoHistory(),
    since: open ? letterShownSince(open.id) : Number.POSITIVE_INFINITY,
  });
}

function step(kind: StepKind): void {
  const owner = ownerOf(kind);
  if (owner === "own") useLetterStore.getState()[kind]();
  if (owner === "other") useResumeStore.getState()[kind]();
}

const undo = () => step("undo");
const redo = () => step("redo");

let state: LetterDocumentState = readState();

function readState(): LetterDocumentState {
  return {
    open: resolved(),
    openStatus: openStatus(),
    undoEpoch: useLetterStore.getState().undoEpoch,
    canUndo: ownerOf("undo") !== null,
    canRedo: ownerOf("redo") !== null,
    undo,
    redo,
  };
}

function isSame(next: LetterDocumentState): boolean {
  return (
    next.open === state.open &&
    next.openStatus === state.openStatus &&
    next.undoEpoch === state.undoEpoch &&
    next.canUndo === state.canUndo &&
    next.canRedo === state.canRedo
  );
}

function getState(): LetterDocumentState {
  const next = readState();
  if (!isSame(next)) state = next;
  return state;
}

type Listener = (now: LetterDocumentState, before: LetterDocumentState) => void;

function subscribe(listener: Listener): () => void {
  let before = getState();
  function notify() {
    const now = getState();
    if (now === before) return;
    const previous = before;
    before = now;
    listener(now, previous);
  }
  const stops = [
    useLetterStore.subscribe(notify),
    useResumeStore.subscribe(notify),
  ];
  return () => {
    for (const stop of stops) stop();
  };
}

/**
 * The open letter on the header and the look of the open résumé. It is read
 * from the two stores and never stored, so an edit of the résumé shows at once.
 */
export const letterDocumentStore = {
  getState,
  getInitialState: getState,
  subscribe,
};

/** A change of the letter as it prints, as a change of what is stored. */
function onContent(change: (document: ResolvedLetter) => ResolvedLetter) {
  return (letter: CoverLetter): CoverLetter => {
    const before = resolved();
    if (!before) return letter;
    const after = change(before);
    return after === before ? letter : letterContent(after);
  };
}

function isWritable(): boolean {
  const open = resolved();
  return open !== null && !isEditFrozen("resume", open.resumeId);
}

/**
 * Writes one text of the open letter. The side panel reads the store, so it
 * needs no word of the edit, as the forms of a résumé do.
 */
function writeLetterText(edit: PageTextEdit): boolean {
  if (!isWritable()) return false;
  useLetterStore
    .getState()
    .updateOpen(
      onContent((letter) => withPageText(letter, edit.address, edit.value)),
    );
  return true;
}

/** The open cover letter, as the shared parts of the editor see it. */
export const LETTER_DOCUMENT: OpenDocument = {
  kind: "letter",
  store: letterDocumentStore,
  writeText: writeLetterText,
  startVisit() {
    const mark = markLetterHistory();
    return (edit) => {
      if (!isWritable()) return false;
      useLetterStore.getState().takeBackOpen(
        onContent((letter) => withPageText(letter, edit.address, edit.value)),
        mark,
      );
      return true;
    };
  },
};
