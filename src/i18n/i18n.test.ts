import { describe, expect, it } from "vitest";
import { de } from "./de";
import { en } from "./en";
import { LANGUAGES, type Language, resolveLanguage } from "./index";
import { plural } from "./plural";

describe("resolveLanguage", () => {
  it("nimmt die gewählte Sprache", () => {
    expect(resolveLanguage("en", ["de-DE"])).toBe("en");
    expect(resolveLanguage("de", ["en-US"])).toBe("de");
    expect(resolveLanguage("hu", ["en-US"])).toBe("hu");
  });
  it("System: erste unterstützte Systemsprache, sonst Englisch", () => {
    expect(resolveLanguage("system", ["de-AT"])).toBe("de");
    expect(resolveLanguage("system", ["DE"])).toBe("de");
    expect(resolveLanguage("system", ["en-GB"])).toBe("en");
    expect(resolveLanguage("system", ["fr-FR"])).toBe("fr");
    expect(resolveLanguage("system", ["pt-PT"])).toBe("pt");
    expect(resolveLanguage("system", ["zh-Hans-CN"])).toBe("zh");
    expect(resolveLanguage("system", ["sv-SE", "cs-CZ"])).toBe("cs");
    expect(resolveLanguage("system", ["hr-HR"])).toBe("bs");
    expect(resolveLanguage("system", ["uk-UA"])).toBe("uk");
    expect(resolveLanguage("system", ["sv-SE"])).toBe("en");
    expect(resolveLanguage("system", [])).toBe("en");
  });
});

/** Alle Schlüsselpfade eines Textobjekts (Funktionen zählen als Blatt). */
function keys(obj: object, prefix = ""): string[] {
  return Object.entries(obj).flatMap(([k, v]) =>
    v && typeof v === "object" ? keys(v as object, `${prefix}${k}.`) : [`${prefix}${k}`],
  );
}

const codes = Object.keys(LANGUAGES) as Language[];
const others = codes.filter((c) => c !== "de");

describe("Übersetzungen", () => {
  it.each(others)("%s hat dieselben Texte wie Deutsch", (code) => {
    const m = LANGUAGES[code].messages;
    expect(keys(m).filter((k) => !k.startsWith("errors.") && !k.startsWith("versionMessages.")).sort()).toEqual(
      keys(de)
        .filter((k) => !k.startsWith("errors.") && !k.startsWith("versionMessages."))
        .sort(),
    );
  });
  it.each(others)("%s übersetzt alle Fehlercodes und Versionsnachrichten", (code) => {
    const m = LANGUAGES[code].messages;
    expect(Object.keys(m.errors).sort()).toEqual(Object.keys(en.errors).sort());
    expect(Object.keys(m.versionMessages).sort()).toEqual(Object.keys(en.versionMessages).sort());
  });
  it.each(codes)("%s: Funktionen liefern Text mit der Zahl", (code) => {
    const m = LANGUAGES[code].messages;
    for (const n of [0, 1, 2, 5, 22]) {
      expect(m.drop.newProjects(n)).toContain(String(n));
      expect(m.library.projectCount(n)).toContain(String(n));
      expect(m.library.versionCount(n)).toContain(String(n));
    }
    expect(m.whatsNew.title("1.2.3")).toContain("1.2.3");
  });
  it("Beispiele", () => {
    expect(en.drop.newProjects(2)).toBe("2 new projects");
    expect(de.drop.newProjects(1)).toBe("1 neues Projekt");
    expect(en.restoredFromMessage(3)).toBe("Restored from version 3");
    expect(LANGUAGES.cs.messages.library.projectCount(3)).toBe("3 projekty");
    expect(LANGUAGES.cs.messages.library.projectCount(5)).toBe("5 projektů");
    expect(LANGUAGES.pl.messages.library.projectCount(22)).toBe("22 projekty");
    expect(LANGUAGES.pl.messages.library.projectCount(25)).toBe("25 projektów");
    expect(LANGUAGES.bs.messages.library.projectCount(21)).toBe("21 projekat");
    expect(LANGUAGES.uk.messages.library.projectCount(21)).toBe("21 проєкт");
    expect(LANGUAGES.uk.messages.library.projectCount(3)).toBe("3 проєкти");
    expect(LANGUAGES.uk.messages.library.projectCount(11)).toBe("11 проєктів");
  });
});

describe("plural", () => {
  it("wählt die Form nach Intl.PluralRules", () => {
    const f = { one: "# a", few: "# b", many: "# c", other: "# d" };
    expect(plural("cs", 1, f)).toBe("1 a");
    expect(plural("cs", 4, f)).toBe("4 b");
    expect(plural("cs", 7, f)).toBe("7 d");
    expect(plural("ja", 1, { other: "# x" })).toBe("1 x");
  });
});
