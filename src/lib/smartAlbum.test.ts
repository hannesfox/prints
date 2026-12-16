import { describe, expect, it } from "vitest";
import { captureQuery, isFiltering, parseAlbumQuery, sameQuery } from "./smartAlbum";

const base = {
  text: "",
  tags: [],
  printers: [],
  filaments: [],
  slicers: [],
  datePreset: "all" as const,
  customFrom: "",
  customTo: "",
  sort: "auto" as const,
  favorites: false,
  kinds: [],
};

describe("smartAlbum", () => {
  it("liest tolerant und normalisiert", () => {
    const q = parseAlbumQuery({ text: " benchy ", tags: ["b", "a", "a", 3], kinds: ["stl", "obj"], datePreset: "x", sort: 1 });
    expect(q.text).toBe("benchy");
    expect(q.tags).toEqual(["a", "b"]);
    expect(q.kinds).toEqual(["stl"]);
    expect(q.datePreset).toBe("all");
    expect(q.sort).toBe("auto");
    expect(q.favorites).toBe(false);
  });

  it("erkennt gleiche Abfragen unabhängig von der Reihenfolge", () => {
    const a = captureQuery({ ...base, tags: ["deko", "auto"] });
    const b = parseAlbumQuery({ tags: ["auto", "deko"] });
    expect(sameQuery(a, b)).toBe(true);
    expect(sameQuery(a, captureQuery({ ...base, tags: ["deko"] }))).toBe(false);
  });

  it("leere Abfrage filtert nicht", () => {
    expect(isFiltering(captureQuery(base))).toBe(false);
    expect(isFiltering(captureQuery({ ...base, favorites: true }))).toBe(true);
    expect(isFiltering(captureQuery({ ...base, kinds: ["3mf"] }))).toBe(true);
    // Sortierung allein ist keine Auswahl
    expect(isFiltering(captureQuery({ ...base, sort: "nameAsc" }))).toBe(false);
  });
});
