import { describe, expect, it } from "vitest";
import { formatBytes, formatPrintTime, formatVersionDate, formatWeight } from "./format";

describe("formatPrintTime", () => {
  it("formatiert Stunden und Minuten", () => {
    expect(formatPrintTime(6120)).toBe("1 h 42 min");
    expect(formatPrintTime(35 * 60)).toBe("35 min");
    expect(formatPrintTime(2 * 3600)).toBe("2 h");
  });
  it("behandelt sehr kurze und sehr lange Zeiten", () => {
    expect(formatPrintTime(20)).toBe("< 1 min");
    expect(formatPrintTime(26 * 3600 + 5 * 60)).toBe("1 d 2 h");
  });
  it("liefert – bei ungültigen Werten", () => {
    expect(formatPrintTime(-1)).toBe("–");
    expect(formatPrintTime(Number.NaN)).toBe("–");
  });
});

describe("formatBytes", () => {
  it("nutzt deutsches Zahlenformat", () => {
    expect(formatBytes(512)).toBe("512 B");
    expect(formatBytes(1536)).toBe("1,5 KB");
    expect(formatBytes(1.4 * 1024 * 1024)).toBe("1,4 MB");
    expect(formatBytes(250 * 1024 * 1024)).toBe("250 MB");
  });
});

describe("formatVersionDate", () => {
  const now = new Date(2026, 11, 10, 18, 0);
  it("heute und gestern", () => {
    expect(formatVersionDate(new Date(2026, 11, 10, 16, 20).toISOString(), now)).toBe("heute 16:20");
    expect(formatVersionDate(new Date(2026, 11, 9, 9, 5).toISOString(), now)).toBe("gestern 09:05");
  });
  it("ältere Daten mit Datum", () => {
    expect(formatVersionDate(new Date(2026, 10, 3, 8, 0).toISOString(), now)).toBe("3. Nov. 2026, 08:00");
  });
  it("ungültig", () => {
    expect(formatVersionDate("kaputt", now)).toBe("–");
  });
});

describe("formatWeight", () => {
  it("wählt Einheit und Genauigkeit", () => {
    expect(formatWeight(8.42)).toBe("8,4 g");
    expect(formatWeight(142.6)).toBe("143 g");
    expect(formatWeight(1240)).toBe("1,24 kg");
    expect(formatWeight(-1)).toBe("–");
    expect(formatWeight(142.6, true)).toBe("≈ 143 g");
  });
});
