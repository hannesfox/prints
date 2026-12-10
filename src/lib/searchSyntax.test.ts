import { describe, expect, it } from "vitest";
import { parseSearch } from "./searchSyntax";

describe("parseSearch", () => {
  it("lässt reinen Freitext unverändert", () => {
    expect(parseSearch("benchy halter")).toMatchObject({ text: "benchy halter", tags: [], kinds: [] });
  });

  it("erkennt tag, typ, Datum und Favoriten", () => {
    const p = parseSearch('benc tag:deko #boot typ:STL typ:stp nach:2026-01-01 vor:2026-06-30 ist:favorit');
    expect(p).toEqual({
      text: "benc",
      tags: ["deko", "boot"],
      kinds: ["stl", "step"],
      after: "2026-01-01",
      before: "2026-06-30",
      favorites: true,
    });
  });

  it("unterstützt Anführungszeichen", () => {
    expect(parseSearch('tag:"ersatz teil" kamera').tags).toEqual(["ersatz teil"]);
    expect(parseSearch('"halter kamera"').text).toBe("halter kamera");
  });

  it("ungültige Werte bleiben Freitext", () => {
    const p = parseSearch("typ:gcode nach:gestern tag: uhr:12");
    expect(p.kinds).toEqual([]);
    expect(p.after).toBeNull();
    expect(p.text).toBe("typ:gcode nach:gestern tag: uhr:12");
  });
});
