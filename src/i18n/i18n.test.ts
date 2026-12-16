import { describe, expect, it } from "vitest";
import { de } from "./de";
import { en } from "./en";
import { resolveLanguage } from "./index";

describe("resolveLanguage", () => {
  it("nimmt die gewählte Sprache", () => {
    expect(resolveLanguage("en", "de-DE")).toBe("en");
    expect(resolveLanguage("de", "en-US")).toBe("de");
  });
  it("System: Deutsch nur bei deutscher Systemsprache", () => {
    expect(resolveLanguage("system", "de-AT")).toBe("de");
    expect(resolveLanguage("system", "DE")).toBe("de");
    expect(resolveLanguage("system", "en-GB")).toBe("en");
    expect(resolveLanguage("system", "fr-FR")).toBe("en");
  });
});

/** Alle Schlüsselpfade eines Textobjekts (Funktionen zählen als Blatt). */
function keys(obj: object, prefix = ""): string[] {
  return Object.entries(obj).flatMap(([k, v]) =>
    v && typeof v === "object" ? keys(v as object, `${prefix}${k}.`) : [`${prefix}${k}`],
  );
}

describe("Übersetzungen", () => {
  it("Englisch hat dieselben Texte wie Deutsch", () => {
    const skip = (k: string) => k.startsWith("errors.") || k.startsWith("versionMessages.");
    expect(keys(en).filter((k) => !skip(k)).sort()).toEqual(keys(de).filter((k) => !skip(k)).sort());
  });
  it("Funktionen liefern Text", () => {
    expect(en.drop.newProjects(2)).toBe("2 new projects");
    expect(de.drop.newProjects(1)).toBe("1 neues Projekt");
    expect(en.restoredFromMessage(3)).toBe("Restored from version 3");
  });
});
