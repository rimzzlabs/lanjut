import { SEED_RESUME } from "@lanjut/resume";
import { O } from "@mobily/ts-belt";
import { beforeEach, describe, expect, it, vi } from "vitest";
import {
  applyExperienceValues,
  toExperienceValues,
} from "@/components/editor/editor-sections/resume-form-adapter-jobs";
import { editLockKey } from "@/lib/edit-lock";
import { pageTextAddress, readPageText } from "@/lib/page-text";
import { useResumeStore } from "@/lib/store";
import { useEditLockStore } from "@/lib/store/edit-lock-store";
import { usePageTextStore, writePageText } from "@/lib/store/page-text-store";
import { resetUndoHistory } from "@/lib/store/resume-store";

const written = (text: string) => ({
  type: "doc",
  content: [{ type: "paragraph", content: [{ type: "text", text }] }],
});

const experience = SEED_RESUME.sections.find(
  (section) => section.type === "experience",
);
const address = O.getExn(
  pageTextAddress(SEED_RESUME, {
    blockId: experience?.entries[0]?.id ?? "",
    part: "body",
  }),
);
const stored = () => {
  const { open } = useResumeStore.getState();
  return open ? readPageText(open, address) : undefined;
};

beforeEach(() => {
  vi.useFakeTimers();
  resetUndoHistory();
  useEditLockStore.setState({ statuses: {} });
  usePageTextStore.setState({ edit: null });
  useResumeStore.setState({
    open: SEED_RESUME,
    openStatus: "ready",
    canUndo: false,
    canRedo: false,
  });
});

describe("writePageText", () => {
  it("writes the text and tells the open forms", () => {
    const edit = { address, value: written("New") };
    expect(writePageText(edit)).toBe(true);
    expect(stored()).toEqual(written("New"));
    expect(usePageTextStore.getState().edit).toBe(edit);
  });

  it("joins fast edits into one undo step, and goes back and forward", () => {
    const before = stored();
    writePageText({ address, value: written("N") });
    writePageText({ address, value: written("Ne") });
    writePageText({ address, value: written("New") });
    useResumeStore.getState().undo();
    expect(stored()).toEqual(before);
    expect(useResumeStore.getState().canUndo).toBe(false);
    useResumeStore.getState().redo();
    expect(stored()).toEqual(written("New"));
    expect(useResumeStore.getState().canRedo).toBe(false);
  });

  it("refuses a résumé that another window edits", () => {
    useEditLockStore.setState({
      statuses: { [editLockKey("resume", SEED_RESUME.id)]: "frozen" },
    });
    expect(writePageText({ address, value: written("New") })).toBe(false);
    expect(usePageTextStore.getState().edit).toBeNull();
    expect(useResumeStore.getState().open).toBe(SEED_RESUME);
  });
});

describe("a form that lists its entries in another order than the store", () => {
  it("writes each entry back under its own id", () => {
    const section = experience ?? { entries: [] };
    const shuffled = {
      ...SEED_RESUME,
      sections: SEED_RESUME.sections.map((item) =>
        item.type === "experience"
          ? { ...item, entries: [...item.entries].reverse() }
          : item,
      ),
    };
    const next = applyExperienceValues(shuffled, toExperienceValues(shuffled));
    const nextSection = next.sections.find(
      (item) => item.type === "experience",
    );
    for (const entry of section.entries) {
      const after = nextSection?.entries.find((item) => item.id === entry.id);
      expect(after?.fields.title).toEqual(entry.fields.title);
    }
  });
});
