import { beforeEach, describe, expect, it } from "vitest";
import { hasActiveFilters, useSearchStore } from "./search";

const s = () => useSearchStore.getState();

describe("useSearchStore", () => {
  beforeEach(() => s().reset());

  it("schaltet Filterwerte um und erkennt aktive Filter", () => {
    expect(hasActiveFilters(s())).toBe(false);
    s().toggle("tags", "deko");
    s().toggle("printers", "MK4");
    expect(s().tags).toEqual(["deko"]);
    expect(hasActiveFilters(s())).toBe(true);
    s().toggle("tags", "deko");
    expect(s().tags).toEqual([]);
  });

  it("Zurücksetzen behält die Sortierung", () => {
    s().setSort("nameAsc");
    s().setText("benchy");
    s().setDatePreset("7d");
    s().reset();
    expect(s()).toMatchObject({ text: "", datePreset: "all", sort: "nameAsc" });
  });
});
