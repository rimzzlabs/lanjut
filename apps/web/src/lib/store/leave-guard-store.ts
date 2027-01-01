import {
  type LetterIndexEntry,
  letterIndexEntry,
} from "@lanjut/resume/letter/letter";
import { A, O } from "@mobily/ts-belt";
import { create } from "zustand";
import { isItemShown } from "../edit-lock";
import type { DocumentRef } from "../routes";
import { isLetterShown } from "../shown-letter";
import { leaveStep, type OpenWork } from "../unsaved-work";
import {
  codeReadSettled,
  hasUnappliedCode,
  useEditorCodeStore,
} from "./editor-code-store";
import { useLetterStore } from "./letter-store";
import { discardOpenLetter } from "./letter-store-windows";
import {
  flushOpenDocuments,
  letterPersistence,
  pauseOpenResumePersist,
  resumeOpenResumePersist,
  settleOpenResumePersist,
} from "./persistence";
import { useResumeStore } from "./resume-store";
import { discardOpenResume } from "./resume-store-windows";
import {
  type SaveStatus,
  useLetterSaveStatusStore,
  useSaveStatusStore,
} from "./save-status-store";

type DocumentKind = "resume" | "letter";

/** What the guard needs to know of the open document of one kind. */
interface GuardedDocument {
  open: () => {
    id: string;
    title: string;
    letter?: LetterIndexEntry;
  } | null;
  /** Whether a view of it is on screen, so its conflict dialog can speak. */
  isShown: (id: string) => boolean;
  /** Its id in an address of the editor. */
  idIn: (to: DocumentRef) => string | undefined;
  status: () => SaveStatus;
  hasUnappliedCode: () => boolean;
  /** Saves the open work as far as it can be saved. */
  settle: () => Promise<void>;
  /** Drops what is not saved. */
  discard: () => Promise<void>;
}

function openLetter() {
  const { open } = useLetterStore.getState();
  if (!open) return null;
  return { id: open.id, title: open.title, letter: letterIndexEntry(open) };
}

const DOCUMENTS: Record<DocumentKind, GuardedDocument> = {
  resume: {
    open: () => useResumeStore.getState().open,
    isShown: (id) => isItemShown("resume", id),
    idIn: (to) => to.id,
    status: () => useSaveStatusStore.getState().status,
    hasUnappliedCode,
    async settle() {
      await codeReadSettled();
      await settleOpenResumePersist();
    },
    discard() {
      useEditorCodeStore.getState().setDraft(null);
      return discardOpenResume();
    },
  },
  letter: {
    open: openLetter,
    isShown: isLetterShown,
    idIn: (to) => to.letterId,
    status: () => useLetterSaveStatusStore.getState().status,
    hasUnappliedCode: () => false,
    settle: letterPersistence.settle,
    discard: discardOpenLetter,
  },
};

/** What the person was about to do when unsaved work stopped them. */
export interface LeaveRequest {
  /** `close` closes the tab of the open résumé. `switch` goes to another document or page. */
  kind: "close" | "switch";
  item: DocumentKind;
  title: string;
  /** The open letter. The dialog names it as the lists do. */
  letter?: LetterIndexEntry;
  /** Goes on with the close or the switch. */
  proceed: () => unknown;
}

interface LeaveGuardState {
  request: LeaveRequest | null;
  /** The person chose to save, and the write is under way. */
  saving: boolean;
  /** That save did not land. */
  saveFailed: boolean;
  /** The last question ended with a close, so the focus goes to the next tab. */
  closed: boolean;
}

const NOTHING_ASKED: LeaveGuardState = {
  request: null,
  saving: false,
  saveFailed: false,
  closed: false,
};

export const useLeaveGuardStore = create<LeaveGuardState>()(
  () => NOTHING_ASKED,
);

/** Where the open document stands now. With none open, nothing can be lost. */
export function readOpenWork(kind: DocumentKind): OpenWork {
  const document = DOCUMENTS[kind];
  const open = document.open();
  if (!open) return { status: "saved", unappliedCode: false, shown: false };
  return {
    status: document.status(),
    unappliedCode: document.hasUnappliedCode(),
    shown: document.isShown(open.id),
  };
}

/** Saves the open work as far as it can be saved, and says where that leaves it. */
async function settleOpenWork(kind: DocumentKind) {
  await DOCUMENTS[kind].settle();
  return leaveStep(readOpenWork(kind));
}

function ask(request: Omit<LeaveRequest, "title" | "letter">) {
  const open = DOCUMENTS[request.item].open();
  useLeaveGuardStore.setState({
    ...NOTHING_ASKED,
    request: { ...request, title: open?.title ?? "", letter: open?.letter },
  });
}

const KINDS: ReadonlyArray<DocumentKind> = ["resume", "letter"];

/**
 * The open documents that a move to this place leaves. A page leaves both. A
 * move between a résumé and its letters leaves the letter only.
 */
function leftBehind(to: DocumentRef | undefined): ReadonlyArray<DocumentKind> {
  return A.filter(KINDS, (kind) => {
    const { open, idIn } = DOCUMENTS[kind];
    const left = open();
    return left !== null && !(to && idIn(to) === left.id);
  });
}

function isUnsaved(kind: DocumentKind): boolean {
  return leaveStep(readOpenWork(kind)) !== "go";
}

/** Whether a question about unsaved work is on screen. */
export function isAskingToLeave(): boolean {
  return useLeaveGuardStore.getState().request !== null;
}

/** Whether a document of either kind holds work that is not saved. */
export function hasUnsavedWork(): boolean {
  return A.some(KINDS, isUnsaved);
}

/**
 * Whether Back or Forward to this place must wait: it leaves unsaved work, or
 * the person has a question to answer first.
 */
export function mustHoldMove(to: DocumentRef | undefined): boolean {
  return isAskingToLeave() || A.some(leftBehind(to), isUnsaved);
}

/**
 * Runs before a move away from an open document, to another one or to a page
 * that shows none (`undefined`). The open work is saved first. If that does
 * not work, the person decides, and `proceed` waits for their choice.
 */
export async function guardSwitch(
  to: DocumentRef | undefined,
  proceed: LeaveRequest["proceed"],
): Promise<void> {
  const left = leftBehind(to);
  await Promise.all(A.map(left, (kind) => DOCUMENTS[kind].settle()));
  const held = A.find(left, isUnsaved);
  if (O.isNone(held)) {
    await proceed();
    return;
  }
  if (leaveStep(readOpenWork(held)) === "conflict") return;
  // The document of the other kind can be unsaved too. It asks next.
  const next = () => guardSwitch(to, proceed);
  ask({ kind: "switch", item: held, proceed: next });
}

/**
 * Warns before a reload or a close of the window drops unsaved work, and saves
 * what still waits. Returns a cleanup.
 */
export function registerUnloadWarning(): () => void {
  const warn = (event: BeforeUnloadEvent) => {
    if (!hasUnsavedWork()) return;
    event.preventDefault();
    void flushOpenDocuments();
  };
  window.addEventListener("beforeunload", warn);
  return () => window.removeEventListener("beforeunload", warn);
}

/**
 * Runs before the tab of the open résumé closes. Its letter is saved first, and
 * asks only when that fails. Unsaved work of the résumé asks at once, and its
 * pending write waits for the answer.
 */
export async function guardClose(
  proceed: LeaveRequest["proceed"],
): Promise<void> {
  const letterStep = await settleOpenWork("letter");
  if (letterStep === "ask") {
    const next = () => guardClose(proceed);
    ask({ kind: "close", item: "letter", proceed: next });
  }
  if (letterStep !== "go") return;
  await codeReadSettled();
  const step = leaveStep(readOpenWork("resume"));
  if (step === "go") await proceed();
  if (step !== "ask") return;
  pauseOpenResumePersist();
  ask({ kind: "close", item: "resume", proceed });
}

/** The person stays, and the work is saved as before. */
export function cancelLeave(): void {
  useLeaveGuardStore.setState(NOTHING_ASKED);
  resumeOpenResumePersist();
}

async function leave(request: LeaveRequest): Promise<void> {
  useLeaveGuardStore.setState({ closed: request.kind === "close" });
  await request.proceed();
}

/** Leaves once the work is saved. If it is not, the question stays open. */
export async function saveAndLeave(): Promise<void> {
  const { request, saving } = useLeaveGuardStore.getState();
  if (!request || saving) return;
  useLeaveGuardStore.setState({ saving: true, saveFailed: false });
  const step = await settleOpenWork(request.item);
  if (useLeaveGuardStore.getState().request !== request) return;
  if (step === "ask") {
    useLeaveGuardStore.setState({ saving: false, saveFailed: true });
    return;
  }
  cancelLeave();
  if (step === "go") await leave(request);
}

/** Leaves and drops the edits that are not saved. */
export async function dropAndLeave(): Promise<void> {
  const request = useLeaveGuardStore.getState().request;
  if (!request) return;
  const dropped = DOCUMENTS[request.item].discard();
  cancelLeave();
  await leave(request);
  await dropped;
}

// The conflict dialog asks about a document that another window changed or
// deleted. It takes over from this question, so the two never stack.
function yieldToConflict(): void {
  const { request } = useLeaveGuardStore.getState();
  if (request === null) return;
  if (leaveStep(readOpenWork(request.item)) === "conflict") cancelLeave();
}

A.forEach([useSaveStatusStore, useLetterSaveStatusStore], (store) => {
  store.subscribe(yieldToConflict);
});
