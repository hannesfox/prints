import { describe, expect, it } from "vitest";
import { exportFileName } from "./useDetail";

describe("exportFileName", () => {
  it("hängt die Versionsnummer vor der Endung an", () => {
    expect(exportFileName("Benchy.3mf", 2)).toBe("Benchy_v2.3mf");
    expect(exportFileName("teile/Rumpf.stl", 7)).toBe("Rumpf_v7.stl");
    expect(exportFileName("ohneEndung", 1)).toBe("ohneEndung_v1");
  });
});
