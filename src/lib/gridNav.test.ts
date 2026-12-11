import { describe, expect, it } from "vitest";
import type { ProjectSummary } from "@/api/types";
import type { GridRow } from "./grouping";
import { navigate } from "./gridNav";

const p = (id: string) => ({ id }) as ProjectSummary;
// Dezember: a b c / d ; November: e f g
const rows: GridRow[] = [
  { kind: "header", key: "h1", label: "Dezember", count: 4 },
  { kind: "tiles", key: "r1", items: [p("a"), p("b"), p("c")] },
  { kind: "tiles", key: "r2", items: [p("d")] },
  { kind: "header", key: "h2", label: "November", count: 3 },
  { kind: "tiles", key: "r3", items: [p("e"), p("f"), p("g")] },
];

describe("navigate", () => {
  it("startet ohne Auswahl bei der ersten Kachel", () => {
    expect(navigate(rows, null, "ArrowDown")).toEqual({ id: "a", rowIndex: 1 });
  });
  it("läuft links/rechts über Zeilen- und Gruppengrenzen", () => {
    expect(navigate(rows, "c", "ArrowRight")?.id).toBe("d");
    expect(navigate(rows, "d", "ArrowRight")).toEqual({ id: "e", rowIndex: 4 });
    expect(navigate(rows, "e", "ArrowLeft")?.id).toBe("d");
    expect(navigate(rows, "a", "ArrowLeft")?.id).toBe("a");
  });
  it("behält beim Hoch/Runter die Spalte, soweit möglich", () => {
    expect(navigate(rows, "c", "ArrowDown")?.id).toBe("d");
    expect(navigate(rows, "d", "ArrowDown")?.id).toBe("e");
    expect(navigate(rows, "g", "ArrowUp")?.id).toBe("d");
    expect(navigate(rows, "b", "ArrowUp")?.id).toBe("b");
  });
  it("Pos1/Ende springen an den Anfang bzw. das Ende", () => {
    expect(navigate(rows, "e", "Home")?.id).toBe("a");
    expect(navigate(rows, "a", "End")).toEqual({ id: "g", rowIndex: 4 });
  });
  it("leeres Raster", () => {
    expect(navigate([], null, "ArrowDown")).toBeNull();
  });
});
