import { describe, expect, it } from "vitest";
import { Box3 } from "three";
import { Group, type Mesh, type MeshStandardMaterial } from "three";
import type { FileKind } from "@/api/types";
import { meshesToGroup } from "./meshPayload";
import { EmptyModelError, normalize, parseModel, UnsupportedPreviewError } from "./loaders";

/** Binäre STL mit einem Dreieck (Z-up, Höhe 4 mm). */
function stl(): ArrayBuffer {
  const buf = new ArrayBuffer(84 + 50);
  const v = new DataView(buf);
  v.setUint32(80, 1, true);
  const pts = [10, 10, 0, 12, 10, 0, 10, 13, 4];
  pts.forEach((p, i) => v.setFloat32(84 + 12 + i * 4, p, true));
  return buf;
}

describe("parseModel", () => {
  it("dreht Z-up nach Y-up und stellt das Modell mittig aufs Bett", async () => {
    const m = await parseModel(stl(), "stl");
    expect(m.triangles).toBe(1);
    const box = new Box3().setFromObject(m.object);
    expect(box.min.y).toBeCloseTo(0);
    expect(box.max.y).toBeCloseTo(4); // Höhe (Z) liegt jetzt auf Y
    expect((box.min.x + box.max.x) / 2).toBeCloseTo(0);
    expect((box.min.z + box.max.z) / 2).toBeCloseTo(0);
    expect(m.center.y).toBeCloseTo(2);
  });

  it("leeres Modell ist ein Fehler statt unendlicher Maße", () => {
    expect(() => normalize(new Group())).toThrow(EmptyModelError);
  });

  it("unbekannter Typ ist ein eigener Fehler", async () => {
    await expect(parseModel(new ArrayBuffer(4), "obj" as FileKind)).rejects.toThrow(UnsupportedPreviewError);
  });

  it("STEP-Netze aus dem Worker werden zu einer normalisierten Gruppe", () => {
    const group = meshesToGroup([
      { position: new Float32Array([0, 0, 0, 10, 0, 0, 0, 10, 5]), color: [1, 0, 0] },
      { position: new Float32Array([0, 0]) }, // unvollständig → übersprungen
    ]);
    expect(group.children).toHaveLength(1);
    const mesh = group.children[0] as Mesh;
    expect((mesh.material as MeshStandardMaterial).color.r).toBeCloseTo(1);
    expect(mesh.geometry.getAttribute("normal")).toBeDefined();
    const m = normalize(group);
    expect(new Box3().setFromObject(m.object).max.y).toBeCloseTo(5);
  });
});
