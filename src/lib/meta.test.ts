import { describe, expect, it } from "vitest";
import { formatMetaValue, metaRows } from "./meta";

describe("metaRows", () => {
  it("ordnet, beschriftet und formatiert", () => {
    const rows = metaRows({
      printer: "Bambu Lab X1 Carbon",
      print_time_s: "6120",
      weight_g: "14.48",
      unbekannt: "x",
    });
    expect(rows.map((r) => [r.label, r.value])).toEqual([
      ["Druckzeit", "1 h 42 min"],
      ["Gewicht", "14,5 g"],
      ["Drucker", "Bambu Lab X1 Carbon"],
    ]);
  });

  it("fasst Maße zusammen", () => {
    const rows = metaRows({ size_x_mm: "20", size_y_mm: "30.25", size_z_mm: "5", triangles: "12345" });
    expect(rows).toEqual([
      { key: "size", label: "Maße", value: "20,0 × 30,3 × 5,0 mm" },
      { key: "triangles", label: "Dreiecke", value: "12.345" },
    ]);
  });

  it("formatiert Einzelwerte für den Vergleich", () => {
    expect(formatMetaValue("weight_g", "3.5")).toBe("3,5 g");
    expect(formatMetaValue("print_time_s", "kaputt")).toBe("kaputt");
    expect(formatMetaValue("size_z_mm", "5")).toBe("5,0 mm");
  });
});
