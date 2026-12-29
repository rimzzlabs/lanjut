import { create } from "zustand";
import { isItemShown } from "../edit-lock";
import { leaveStep, type OpenWork } from "../unsaved-work";
import {
  codeReadSettled,
  hasUnappliedCode,
  useEditorCodeStore,
} from "./editor-code-store";
import {
  pauseOpenResumePersist,
  resumeOpenResumePersist,
  settleOpenResumePersist,
} from "./persistence";
import { useResumeStore } from "./resume-store";
import { discardOpenResume } from "./resume-store-windows";
import { useSaveStatusStore } from "./save-status-store";

/** What the person was about to do when unsaved work stopped them. */
export interface LeaveRequest {
  /** `close` closes the tab of the open résumé. `switch` opens another one. */
  kind: "close" | "switch";
  title: string;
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

/** Where the open résumé stands now. With none open, nothing can be lost. */
export function readOpenWork(): OpenWork {
  const open = useResumeStore.getState().open;
  if (!open) return { status: "saved", unappliedCode: false, shown: false };
  return {
    status: useSaveStatusStore.getState().status,
    unappliedCode: hasUnappliedCode(),
    shown: isItemShown("resume", open.id),
  };
}

/** Saves the open work as far as it can be saved, and says where that leaves it. */
async function settleOpenWork() {
  await codeReadSettled();
  await settleOpenResumePersist();
  return leaveStep(readOpenWork());
}

function ask(kind: LeaveRequest["kind"], proceed: LeaveRequest["proceed"]) {
  const title = useResumeStore.getState().open?.title ?? "";
  useLeaveGuardStore.setState({
    ...NOTHING_ASKED,
    request: { kind, title, proceed },
  });
}

/**
 * Whether Back or Forward to this page must wait: it puts another résumé in
 * the place of unsaved work, or the person has a question to answer first.
 */
export function mustHoldMove(id: string | undefined): boolean {
  if (useLeaveGuardStore.getState().request !== null) return true;
  const open = useResumeStore.getState().open;
  if (!open || id === undefined || id === open.id) return false;
  return leaveStep(readOpenWork()) !== "go";
}

/**
 * Runs before another résumé takes the place of the open one. The open work
 * is saved first. If that does not work, the person decides, and `proceed`
 * waits for their choice.
 */
export async function guardSwitch(
  id: string | undefined,
  proceed: LeaveRequest["proceed"],
): Promise<void> {
  const open = useResumeStore.getState().open;
  if (!open || id === undefined || id === open.id) {
    await proceed();
    return;
  }
  const step = await settleOpenWork();
  if (step === "go") await proceed();
  if (step === "ask") ask("switch", proceed);
}

/**
 * Runs before the tab of the open résumé closes. Unsaved work asks at once,
 * and its pending write waits for the answer.
 */
export async function guardClose(
  proceed: LeaveRequest["proceed"],
): Promise<void> {
  await codeReadSettled();
  const step = leaveStep(readOpenWork());
  if (step === "go") await proceed();
  if (step !== "ask") return;
  pauseOpenResumePersist();
  ask("close", proceed);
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
  const step = await settleOpenWork();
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
  useEditorCodeStore.getState().setDraft(null);
  const dropped = discardOpenResume();
  cancelLeave();
  await leave(request);
  await dropped;
}

// The conflict dialog asks about a résumé that another window changed or
// deleted. It takes over from this question, so the two never stack.
useSaveStatusStore.subscribe(() => {
  if (useLeaveGuardStore.getState().request === null) return;
  if (leaveStep(readOpenWork()) === "conflict") cancelLeave();
});
