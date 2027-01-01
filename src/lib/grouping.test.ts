import { describe, expect, it } from "vitest";
import type { ProjectSummary } from "@/api/types";
import { buildRows, headerIndexFor, monthKey, monthLabel } from "./grouping";

const p = (id: string, createdAt: string): ProjectSummary => ({
  id,
  name: id,
  folderName: id,
  createdAt,
  updatedAt: createdAt,
  favorite: false,
  kinds: ["3mf"],
  fileCount: 1,
  versionCount: 1,
  coverVersionId: null,
  thumbnailPath: null,
  thumbnailPending: false,
  coverKind: "3mf",
  coverSize: 1,
  printTimeS: null,
  weightG: null,
  weightEstimated: false,
});

// Mitte des Tages → unabhängig von der Zeitzone der Testmaschine
const items = [
  p("a", "2026-12-10T12:00:00Z"),
  p("b", "2026-12-02T12:00:00Z"),
  p("c", "2026-12-01T12:00:00Z"),
  p("d", "2026-11-15T12:00:00Z"),
];

describe("grouping", () => {
  it("bildet Monatsschlüssel und deutsche Beschriftung", () => {
    expect(monthKey("2026-03-15T12:00:00Z")).toBe("2026-03");
    expect(monthLabel("2026-12-15T12:00:00Z")).toBe("Dezember 2026");
  });

  it("teilt in Monatsgruppen und Zeilen", () => {
    const rows = buildRows(items, 2, "createdAt");
    expect(rows.map((r) => (r.kind === "header" ? r.label : r.items.map((i) => i.id).join("")))).toEqual([
      "Dezember 2026",
      "ab",
      "c",
      "November 2026",
      "d",
    ]);
    expect(rows[0]).toMatchObject({ count: 3 });
    expect(new Set(rows.map((r) => r.key)).size).toBe(rows.length);
  });

  it("ohne Datumsfeld keine Überschriften", () => {
    const rows = buildRows(items, 3, null);
    expect(rows.map((r) => r.kind)).toEqual(["tiles", "tiles"]);
    expect(headerIndexFor(rows, 1)).toBe(-1);
  });

  it("leere Liste ergibt keine Zeilen", () => {
    expect(buildRows([], 5, "createdAt")).toEqual([]);
  });

  it("findet die zugehörige Überschrift", () => {
    const rows = buildRows(items, 2, "createdAt");
    expect(headerIndexFor(rows, 2)).toBe(0);
    expect(headerIndexFor(rows, 4)).toBe(3);
    expect(headerIndexFor(rows, 3)).toBe(3);
  });
});
