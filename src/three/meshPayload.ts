// Austauschformat zwischen STEP-Worker und Hauptthread (übertragbare Arrays).
import { BufferAttribute, BufferGeometry, Color, Group, Mesh, MeshStandardMaterial } from "three";

export interface MeshPayload {
  position: Float32Array;
  normal?: Float32Array;
  index?: Uint32Array;
  /** RGB 0..1 */
  color?: [number, number, number];
}

export type WorkerRequest = { id: number; bytes: ArrayBuffer };
export type WorkerResponse =
  | { id: number; ok: true; meshes: MeshPayload[] }
  | { id: number; ok: false; error: string };

/** Puffer, die per postMessage übertragen (nicht kopiert) werden. */
export function transferables(meshes: MeshPayload[]): ArrayBuffer[] {
  const out: ArrayBuffer[] = [];
  for (const m of meshes) {
    for (const a of [m.position, m.normal, m.index]) {
      if (a && a.buffer instanceof ArrayBuffer) out.push(a.buffer);
    }
  }
  return out;
}

/** Netze zu einer three.js-Gruppe (Einheit mm, noch Z-up). */
export function meshesToGroup(meshes: MeshPayload[]): Group {
  const group = new Group();
  for (const m of meshes) {
    if (m.position.length < 9) continue;
    const g = new BufferGeometry();
    g.setAttribute("position", new BufferAttribute(m.position, 3));
    if (m.normal && m.normal.length === m.position.length) g.setAttribute("normal", new BufferAttribute(m.normal, 3));
    if (m.index && m.index.length > 0) g.setIndex(new BufferAttribute(m.index, 1));
    if (!g.getAttribute("normal")) g.computeVertexNormals();
    const material = new MeshStandardMaterial({ color: 0xa9b2bc, roughness: 0.55, metalness: 0.05 });
    if (m.color) material.color = new Color(m.color[0], m.color[1], m.color[2]);
    group.add(new Mesh(g, material));
  }
  return group;
}
