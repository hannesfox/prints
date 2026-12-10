import { describe, expect, it } from "vitest";
import type { SlicerInfo } from "@/api/types";
import { defaultSlicerFor, nameFromPath } from "./slicers";

const s = (id: string): SlicerInfo => ({ id, name: id, path: `/x/${id}`, launch: "direct", detected: true });

describe("defaultSlicerFor", () => {
  it("nimmt den Standard des Typs, sonst den ersten", () => {
    const list = [s("bambu"), s("prusa")];
    expect(defaultSlicerFor("stl", list, {})?.id).toBe("bambu");
    expect(defaultSlicerFor("stl", list, { stl: "prusa" })?.id).toBe("prusa");
    expect(defaultSlicerFor("stl", list, { stl: "entfernt" })?.id).toBe("bambu");
    expect(defaultSlicerFor("3mf", [], {})).toBeNull();
  });
});

describe("nameFromPath", () => {
  it("leitet einen Namen ab", () => {
    expect(nameFromPath("/Applications/UltiMaker Cura.app")).toBe("UltiMaker Cura");
    expect(nameFromPath("C:\\Tools\\SuperSlicer\\superslicer.exe")).toBe("superslicer");
    expect(nameFromPath("/home/a/Apps/Orca.AppImage")).toBe("Orca");
  });
});
