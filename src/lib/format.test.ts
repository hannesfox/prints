import { describe, expect, it } from "vitest";
import { formatBytes, formatPrintTime } from "./format";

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
