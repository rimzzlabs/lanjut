import { describe, expect, it } from "vitest";
import { createApplication, stageSince, withStage } from "../src/application";

const NOW = "2026-12-28T10:00:00.000Z";
const LATER = "2026-12-29T10:00:00.000Z";

describe("withStage", () => {
  it("dates the move and the first time the application is sent", () => {
    const saved = createApplication("profile-1", "app-1");
    const applied = withStage(saved, "applied", NOW);
    expect(applied.stage).toBe("applied");
    expect(applied.appliedAt).toBe(NOW);
    expect(applied.stageChangedAt).toBe(NOW);
    expect(stageSince(applied)).toBe(NOW);

    const interview = withStage(applied, "interview", LATER);
    expect(interview.appliedAt).toBe(NOW);
    expect(interview.stageChangedAt).toBe(LATER);
  });

  it("returns the same object when the stage does not change", () => {
    const saved = createApplication("profile-1", "app-1");
    expect(withStage(saved, "saved", NOW)).toBe(saved);
  });

  it("does not date a sent application while it stays saved", () => {
    const saved = createApplication("profile-1", "app-1");
    expect(saved.appliedAt).toBeUndefined();
    expect(stageSince(saved)).toBe(saved.createdAt);
  });
});
