import { describe, expect, it } from "vitest";
import type { DropReport } from "@/api/types";
import { de } from "@/i18n/de";
import { dropSummary } from "./dropSummary";

const empty: DropReport = { newProjects: [], projectIds: [], filesAdded: 0, newVersions: 0, unchanged: 0, skipped: [], errors: [] };
const issue = { name: "x", message: "y" };

describe("dropSummary", () => {
  it("neue Projekte", () => {
    const r = { ...empty, newProjects: [{ projectId: "a", name: "A" }, { projectId: "b", name: "B" }], filesAdded: 3 };
    expect(dropSummary(r, de)).toEqual({ text: "2 neue Projekte", tone: "success" });
  });
  it("in ein Projekt: Dateien, Versionen, Übersprungenes", () => {
    const r = { ...empty, filesAdded: 1, newVersions: 2, skipped: [issue] };
    expect(dropSummary(r, de).text).toBe("1 Datei hinzugefügt · 2 neue Versionen · 1 Element übersprungen (keine 3D-Datei)");
    expect(dropSummary(r, de).tone).toBe("success");
  });
  it("nichts Passendes", () => {
    expect(dropSummary({ ...empty, skipped: [issue] }, de)).toEqual({ text: de.drop.nothing, tone: "warning" });
  });
  it("Fehler und Unverändertes", () => {
    expect(dropSummary({ ...empty, errors: [issue] }, de).tone).toBe("warning");
    expect(dropSummary({ ...empty, unchanged: 1 }, de)).toEqual({ text: "1 unverändert", tone: "warning" });
  });
});
