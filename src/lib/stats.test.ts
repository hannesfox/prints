import { describe, expect, it } from "vitest";
import type { Settings, StatRow } from "@/api/types";
import { materialCost } from "./cost";
import { fillMonths, sumBy } from "./stats";

const prices = { currency: "EUR", filamentPricePerKg: 20, filamentPrices: { PETG: 30 } } as unknown as Settings;
const row = (r: Partial<StatRow>): StatRow => ({
  month: "2026-11",
  filament: "PLA",
  printer: "",
  files: 1,
  weightG: 100,
  printTimeS: 60,
  ...r,
});

describe("materialCost", () => {
  it("nutzt den eigenen Preis nur bei genau einem Material", () => {
    expect(materialCost(500, "PLA", prices)).toBeCloseTo(10);
    expect(materialCost(500, "PETG", prices)).toBeCloseTo(15);
    expect(materialCost(500, "PETG, PLA", prices)).toBeCloseTo(10);
  });
  it("liefert nichts ohne Preis oder Gewicht", () => {
    expect(materialCost(500, "PLA", { ...prices, filamentPricePerKg: 0 })).toBeNull();
    expect(materialCost(Number.NaN, "PLA", prices)).toBeNull();
    expect(materialCost(500, "PLA", undefined)).toBeNull();
  });
});

describe("Statistik", () => {
  it("summiert je Schlüssel", () => {
    const [a, b] = sumBy([row({}), row({}), row({ filament: "PETG" })], (r) => r.filament, prices);
    expect(a).toEqual({ key: "PLA", weight: 200, time: 120, cost: 4 });
    expect(b.cost).toBeCloseTo(3);
  });
  it("füllt Monatslücken über den Jahreswechsel", () => {
    const months = sumBy([row({ month: "2027-02" }), row({ month: "2026-11" })], (r) => r.month);
    expect(fillMonths(months).map((m) => m.key)).toEqual(["2026-11", "2026-12", "2027-01", "2027-02"]);
    expect(fillMonths([])).toEqual([]);
  });
});
