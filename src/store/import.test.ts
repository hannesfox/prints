import { beforeEach, describe, expect, it } from "vitest";
import { progressPercent, useImportStore } from "./import";

describe("progressPercent", () => {
  it("rechnet Prozent und fängt 0 ab", () => {
    expect(progressPercent(null)).toBe(0);
    expect(progressPercent({ done: 0, total: 0, current: "" })).toBe(0);
    expect(progressPercent({ done: 1, total: 3, current: "" })).toBe(33);
    expect(progressPercent({ done: 3, total: 3, current: "" })).toBe(100);
  });
});

describe("useImportStore", () => {
  beforeEach(() => useImportStore.getState().reset());

  it("durchläuft die Phasen", () => {
    const s = useImportStore.getState();
    s.started();
    expect(useImportStore.getState().phase).toBe("running");
    s.setProgress({ done: 1, total: 2, current: "a.stl" });
    expect(useImportStore.getState().progress?.current).toBe("a.stl");
    s.finished({ imported: 2, updated: 0, skipped: 0, errors: [], projectIds: ["p"] });
    expect(useImportStore.getState().phase).toBe("finished");
    expect(useImportStore.getState().report?.imported).toBe(2);
  });
});
