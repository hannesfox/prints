import { describe, expect, it } from "vitest";
import { LANGUAGES, type Language } from "@/i18n";
import { compareVersions, notesSince, RELEASE_NOTES, type ReleaseNotes } from "./releaseNotes";
import { FIRST_RUN, showFrom } from "./seen";

const sample: ReleaseNotes[] = [
  { version: "0.5.0", notes: { de: ["a5"], en: ["e5"] } },
  { version: "0.6.0", notes: { de: ["a6"], en: ["e6"], fr: ["f6"] } },
  { version: "1.0.0", notes: { de: ["a10"], en: ["e10"] } },
];

describe("compareVersions", () => {
  it("vergleicht numerisch", () => {
    expect(compareVersions("0.10.0", "0.9.9")).toBe(1);
    expect(compareVersions("1.0.0", "1.0")).toBe(0);
    expect(compareVersions("0.4.1", "0.5.0")).toBe(-1);
    expect(compareVersions("0.5.0-beta", "0.5.0")).toBe(0);
  });
});

describe("notesSince", () => {
  it("nur Versionen nach der zuletzt gesehenen bis zur aktuellen, neueste zuerst", () => {
    expect(notesSince("0.4.0", "0.6.0", "de", sample)).toEqual([
      { version: "0.6.0", items: ["a6"] },
      { version: "0.5.0", items: ["a5"] },
    ]);
    expect(notesSince("0.6.0", "0.6.0", "de", sample)).toEqual([]);
  });
  it("fehlende Sprache → Englisch", () => {
    expect(notesSince("0.5.0", "0.6.0", "fr", sample)[0]!.items).toEqual(["f6"]);
    expect(notesSince("0.4.0", "0.5.0", "fr", sample)[0]!.items).toEqual(["e5"]);
  });
  it("die echten Notizen sind sortiert, nicht leer und in allen Sprachen", () => {
    const versions = RELEASE_NOTES.map((r) => r.version);
    expect([...versions].sort((a, b) => compareVersions(b, a))).toEqual(versions);
    for (const r of RELEASE_NOTES) {
      for (const lang of Object.keys(LANGUAGES) as Language[]) {
        const items = r.notes[lang] ?? [];
        expect(items.length, `${r.version}/${lang}`).toBeGreaterThan(0);
        expect(items.length, `${r.version}/${lang}`).toBe(r.notes.de.length);
      }
    }
  });
});

describe("showFrom", () => {
  it("Ersteinrichtung zeigt nichts", () => expect(showFrom(FIRST_RUN, "0.5.0")).toBeNull());
  it("gleiche Version zeigt nichts", () => expect(showFrom("0.5.0", "0.5.0")).toBeNull());
  it("Update ab gesehener Version", () => expect(showFrom("0.5.0", "0.6.0")).toBe("0.5.0"));
  it("Update von einer Version ohne Merker", () => expect(showFrom(null, "0.5.0")).toBe("0.4.0"));
});
