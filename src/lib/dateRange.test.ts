import { describe, expect, it } from "vitest";
import { dayRange, intersect, presetRange } from "./dateRange";

const now = new Date(2026, 11, 10, 15, 30);
const local = (y: number, m: number, d: number) => new Date(y, m - 1, d).toISOString();

describe("presetRange", () => {
  it("berechnet Zeiträume in lokaler Zeit", () => {
    expect(presetRange("today", now)).toEqual({ from: local(2026, 12, 10), to: null });
    expect(presetRange("7d", now).from).toBe(local(2026, 12, 4));
    expect(presetRange("30d", now).from).toBe(local(2026, 11, 11));
    expect(presetRange("year", now).from).toBe(local(2026, 1, 1));
    expect(presetRange("all", now)).toEqual({ from: null, to: null });
  });

  it("benutzerdefiniert schließt den Endtag ein", () => {
    expect(presetRange("custom", now, { from: "2026-03-01", to: "2026-03-31" })).toEqual({
      from: local(2026, 3, 1),
      to: local(2026, 4, 1),
    });
    expect(dayRange(null, "kaputt")).toEqual({ from: null, to: null });
  });

  it("schneidet Bereiche", () => {
    const a = { from: local(2026, 1, 1), to: null };
    const b = { from: local(2026, 6, 1), to: local(2026, 7, 1) };
    expect(intersect(a, b)).toEqual(b);
    expect(intersect({ from: null, to: null }, a)).toEqual(a);
  });
});
