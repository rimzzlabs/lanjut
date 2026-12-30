import { SEED_RESUME } from "@lanjut/resume";
import { O } from "@mobily/ts-belt";
import { describe, expect, it } from "vitest";
import {
  dropStepsSince,
  EMPTY_HISTORY,
  followBackgroundMove,
  historyFor,
  parkHistory,
  recordBackgroundEdit,
  recordEdit,
  redoStep,
  stepOwner,
  undoStep,
} from "@/lib/undo-history";

const titled = (title: string, revision = 1) => ({
  ...SEED_RESUME,
  id: "a",
  title,
  revision,
});

describe("dropStepsSince", () => {
  const mark = recordEdit(EMPTY_HISTORY, titled("one"), 1000);

  it("forgets the steps of an edit that was taken back", () => {
    const next = recordEdit(mark, titled("two"), 5000);
    const later = recordEdit(next, titled("three"), 9000);
    const kept = dropStepsSince(later, mark);
    expect(kept.past.map((item) => item.title)).toEqual(["one"]);
    expect(kept.future).toEqual([]);
  });

  it("gives an empty history back when the edit was the first one", () => {
    expect(dropStepsSince(mark, EMPTY_HISTORY).past).toEqual([]);
  });

  it("keeps the redo steps when nothing changed since", () => {
    const back = O.getExn(undoStep(mark, titled("two"))).history;
    expect(dropStepsSince(back, back)).toBe(back);
  });

  it("starts a new step for the next edit", () => {
    const kept = dropStepsSince(mark, mark);
    const other = dropStepsSince(recordEdit(mark, titled("two"), 5000), mark);
    expect(kept.groupUntil).toBe(mark.groupUntil);
    expect(recordEdit(other, titled("x"), 5001).past).toHaveLength(2);
  });
});

describe("undo and redo", () => {
  it("joins edits that land close together into one step", () => {
    const first = recordEdit(EMPTY_HISTORY, titled("one"), 1000);
    const second = recordEdit(first, titled("two"), 1200);
    const third = recordEdit(second, titled("three"), 5000);
    expect(second.past).toHaveLength(1);
    expect(third.past.map((item) => item.title)).toEqual(["one", "three"]);
  });

  it("goes back a step and forward again", () => {
    const history = recordEdit(EMPTY_HISTORY, titled("one"), 1000);
    const back = O.getExn(undoStep(history, titled("two")));
    expect(back.document.title).toBe("one");
    const forward = O.getExn(redoStep(back.history, back.document));
    expect(forward.document.title).toBe("two");
    expect(O.isNone(undoStep(back.history, back.document))).toBe(true);
  });

  it("keeps the last 100 steps", () => {
    const steps = Array.from({ length: 120 }, (_, index) => index);
    const history = steps.reduce(
      (acc, step) => recordEdit(acc, titled(String(step)), (step + 1) * 1000),
      EMPTY_HISTORY,
    );
    expect(history.past).toHaveLength(100);
    expect(history.past[0]?.title).toBe("20");
  });
});

describe("the history of a background tab", () => {
  const history = recordEdit(EMPTY_HISTORY, titled("one"), 1000);
  const parked = parkHistory({}, "a", { history, revision: 4 });

  it("comes back at the revision this window last saw", () => {
    expect(historyFor(parked, "a", 4).past).toHaveLength(1);
  });

  it("is dropped after another window wrote the résumé", () => {
    expect(historyFor(parked, "a", 5)).toBe(EMPTY_HISTORY);
    expect(historyFor(parked, "b", 4)).toBe(EMPTY_HISTORY);
  });

  it("takes a rename from the sidebar as one more step", () => {
    const next = recordBackgroundEdit(parked, {
      before: titled("two", 4),
      written: titled("renamed", 5),
    });
    const restored = historyFor(next, "a", 5);
    expect(restored.past.map((item) => item.title)).toEqual(["one", "two"]);
  });

  it("follows the résumé to its new profile", () => {
    const next = followBackgroundMove(parked, {
      before: titled("two", 4),
      written: { ...titled("two", 5), profileId: "p2" },
    });
    const restored = historyFor(next, "a", 5);
    expect(restored.past.map((item) => item.profileId)).toEqual(["p2"]);
  });

  it("stays dropped when a move follows another window's write", () => {
    const next = followBackgroundMove(parked, {
      before: titled("two", 7),
      written: { ...titled("two", 8), profileId: "p2" },
    });
    expect(historyFor(next, "a", 8)).toBe(EMPTY_HISTORY);
  });
});

describe("the undo of a letter and of the look of its résumé", () => {
  const letter = recordEdit(EMPTY_HISTORY, titled("letter"), 5000);
  const look = recordEdit(EMPTY_HISTORY, titled("look"), 9000);
  const both = { own: letter, other: look, since: 1000 };

  it("takes the last edit back first", () => {
    expect(stepOwner("undo", both)).toBe("other");
    expect(stepOwner("undo", { ...both, own: look, other: letter })).toBe(
      "own",
    );
  });

  it("leaves an edit alone from before the letter was on screen", () => {
    expect(stepOwner("undo", { ...both, since: 9001 })).toBe("own");
    expect(
      stepOwner("undo", { ...both, own: EMPTY_HISTORY, since: 9001 }),
    ).toBeNull();
  });

  it("brings the edits back in the order that they were made", () => {
    const own = O.getExn(undoStep(letter, titled("now"))).history;
    const other = O.getExn(undoStep(look, titled("now"))).history;
    expect(stepOwner("undo", { own, other, since: 0 })).toBeNull();
    expect(stepOwner("redo", { own, other, since: 0 })).toBe("own");
    expect(stepOwner("redo", { own: letter, other, since: 0 })).toBe("other");
  });

  it("keeps the time of a step over an undo and a redo", () => {
    const back = O.getExn(undoStep(letter, titled("now")));
    const again = O.getExn(redoStep(back.history, back.document)).history;
    expect(again.pastAt).toEqual(letter.pastAt);
  });
});
