import { beforeEach, describe, expect, it } from "vitest";
import { useDetailStore } from "./detail";

const s = () => useDetailStore.getState();

describe("useDetailStore", () => {
  beforeEach(() => s().close());

  it("öffnet und schließt ein Projekt und setzt die Auswahl zurück", () => {
    s().open("p1");
    s().selectFile("f1");
    s().selectVersion("v1");
    s().open("p2");
    expect(s()).toMatchObject({ projectId: "p2", fileId: null, versionId: null });
    s().close();
    expect(s().projectId).toBeNull();
  });

  it("Dateiwechsel setzt Version und Vergleich zurück", () => {
    s().open("p");
    s().selectFile("a");
    s().selectVersion("v");
    s().toggleCompare("v");
    s().selectFile("a");
    expect(s().versionId).toBe("v");
    s().selectFile("b");
    expect(s()).toMatchObject({ versionId: null, compareIds: [] });
  });

  it("merkt höchstens zwei Versionen zum Vergleich", () => {
    s().toggleCompare("a");
    s().toggleCompare("b");
    s().toggleCompare("c");
    expect(s().compareIds).toEqual(["b", "c"]);
    s().toggleCompare("b");
    expect(s().compareIds).toEqual(["c"]);
  });

  it("vergleicht nur mit genau zwei Versionen", () => {
    s().toggleCompare("a");
    s().setComparing(true);
    expect(s().comparing).toBe(false);
    s().toggleCompare("b");
    s().setComparing(true);
    expect(s().comparing).toBe(true);
  });
});
