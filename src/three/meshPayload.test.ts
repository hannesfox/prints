import { describe, expect, it } from "vitest";
import type { Mesh } from "three";
import { decodeMeshBuffer, meshesToGroup } from "./meshPayload";
import { modelFromMeshes } from "./loaders";

/** Baut einen Puffer wie `threemf_mesh::encode` in Rust. */
function encode(
  meshes: { pos: number[]; idx: number[]; plate: number; color?: [number, number, number]; nrm?: number[] }[],
) {
  const size = 8 + meshes.reduce((s, m) => s + 28 + (m.pos.length + (m.nrm?.length ?? 0) + m.idx.length) * 4, 0);
  const buf = new ArrayBuffer(size);
  const v = new DataView(buf);
  [..."PVM2"].forEach((c, i) => v.setUint8(i, c.charCodeAt(0)));
  v.setUint32(4, meshes.length, true);
  let o = 8;
  for (const m of meshes) {
    v.setUint32(o, m.pos.length / 3, true);
    v.setUint32(o + 4, m.idx.length, true);
    v.setInt32(o + 8, m.plate, true);
    v.setUint32(o + 12, (m.color ? 1 : 0) | (m.nrm ? 2 : 0), true);
    (m.color ?? [0, 0, 0]).forEach((c, i) => v.setFloat32(o + 16 + i * 4, c, true));
    o += 28;
    m.pos.forEach((p) => (v.setFloat32(o, p, true), (o += 4)));
    m.nrm?.forEach((p) => (v.setFloat32(o, p, true), (o += 4)));
    m.idx.forEach((p) => (v.setUint32(o, p, true), (o += 4)));
  }
  return buf;
}

const tri = [0, 0, 0, 10, 0, 0, 0, 10, 5];

describe("3MF-Geometrie aus dem Backend", () => {
  it("dekodiert Netze, Farben und Platten", () => {
    const meshes = decodeMeshBuffer(
      encode([
        { pos: tri, idx: [0, 1, 2], plate: -1, color: [1, 0, 0] },
        { pos: tri, idx: [0, 2, 1], plate: 2, nrm: [0, 0, 1, 0, 0, 1, 0, 0, 1] },
      ]),
    );
    expect(meshes[0].normal).toBeUndefined();
    expect(Array.from(meshes[1].normal ?? [])).toEqual([0, 0, 1, 0, 0, 1, 0, 0, 1]);
    expect(meshes).toHaveLength(2);
    expect(Array.from(meshes[0].position)).toEqual(tri);
    expect(Array.from(meshes[1].index ?? [])).toEqual([0, 2, 1]);
    expect(meshes[0].color).toEqual([1, 0, 0]);
    expect(meshes[0].plate).toBeUndefined();
    expect(meshes[1].plate).toBe(2);
    expect((meshesToGroup(meshes).children[1] as Mesh).userData.plate).toBe(2);
  });

  it("Platten-Tabs nur bei mehr als einer Platte", () => {
    const one = decodeMeshBuffer(encode([{ pos: tri, idx: [0, 1, 2], plate: 1 }]));
    expect(modelFromMeshes(one).plates).toBeUndefined();
    const two = decodeMeshBuffer(
      encode([
        { pos: tri, idx: [0, 1, 2], plate: 2 },
        { pos: tri, idx: [0, 1, 2], plate: 1 },
      ]),
    );
    expect(modelFromMeshes(two).plates).toEqual([1, 2]);
  });

  it("lehnt fremde Daten ab", () => {
    expect(() => decodeMeshBuffer(new ArrayBuffer(8))).toThrow();
  });
});
