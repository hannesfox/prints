import { describe, expect, it } from "vitest";
import { en } from "@/i18n/en";
import { versionMessage } from "./versionMessage";

describe("versionMessage", () => {
  it("übersetzt bekannte Nachrichten", () => {
    expect(versionMessage("Importiert", en)).toBe("Imported");
    expect(versionMessage("Wiederhergestellt aus Version 2", en)).toBe("Restored from version 2");
    // Deutsch: unverändert
    expect(versionMessage("Importiert")).toBe("Importiert");
  });
  it("lässt Unbekanntes unverändert", () => {
    expect(versionMessage("funktioniert gut", en)).toBe("funktioniert gut");
  });
});
