import { describe, expect, it } from "vitest";
import type { StatRow } from "@/api/types";
import { fillMonths, sumBy } from "./stats";

const row = (r: Partial<StatRow>): StatRow => ({
  month: "2026-11",
  filament: "PLA",
  printer: "",
  files: 1,
  weightG: 100,
  printTimeS: 60,
  estimated: false,
  ...r,
});

describe("Statistik", () => {
  it("summiert je Schlüssel", () => {
    const [a, b] = sumBy([row({}), row({}), row({ filament: "PETG" })], (r) => r.filament);
    expect(a).toEqual({ key: "PLA", weight: 200, time: 120 });
    expect(b.weight).toBe(100);
  });
  it("füllt Monatslücken über den Jahreswechsel", () => {
    const months = sumBy([row({ month: "2027-02" }), row({ month: "2026-11" })], (r) => r.month);
    expect(fillMonths(months).map((m) => m.key)).toEqual(["2026-11", "2026-12", "2027-01", "2027-02"]);
    expect(fillMonths([])).toEqual([]);
  });
});
