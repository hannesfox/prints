// Austauschformat zwischen STEP-Worker und Hauptthread (übertragbare Arrays).
import { BufferAttribute, BufferGeometry, Color, Group, Mesh, MeshStandardMaterial, SRGBColorSpace } from "three";

export interface MeshPayload {
  position: Float32Array;
  normal?: Float32Array;
  index?: Uint32Array;
  /** RGB 0..1 */
  color?: [number, number, number];
  /** Platte (3MF von Bambu Studio/OrcaSlicer) */
  plate?: number;
}

/**
 * Binärformat von `read_model_mesh` (Rust `formats::threemf_mesh::encode`):
 * "PVM2", u32 Anzahl; je Netz u32 Punkte, u32 Indizes, i32 Platte, u32 Flags
 * (Bit 0 Farbe, Bit 1 Normalen), f32 r, g, b, dann Positionen (f32),
 * ggf. Normalen (f32) und Indizes (u32). Alles Little Endian,
 * 4-Byte-ausgerichtet → Arrays sind Sichten ohne Kopie.
 */
export function decodeMeshBuffer(buf: ArrayBuffer): MeshPayload[] {
  const view = new DataView(buf);
  const magic = String.fromCharCode(view.getUint8(0), view.getUint8(1), view.getUint8(2), view.getUint8(3));
  if (magic !== "PVM2") throw new Error("Unbekanntes Geometrieformat");
  const count = view.getUint32(4, true);
  const out: MeshPayload[] = [];
  let o = 8;
  for (let i = 0; i < count; i++) {
    const vertices = view.getUint32(o, true);
    const indices = view.getUint32(o + 4, true);
    const plate = view.getInt32(o + 8, true);
    const flags = view.getUint32(o + 12, true);
    const hasColor = (flags & 1) !== 0;
    const color: [number, number, number] = [
      view.getFloat32(o + 16, true),
      view.getFloat32(o + 20, true),
      view.getFloat32(o + 24, true),
    ];
    o += 28;
    const position = new Float32Array(buf, o, vertices * 3);
    o += vertices * 12;
    let normal: Float32Array | undefined;
    if (flags & 2) {
      normal = new Float32Array(buf, o, vertices * 3);
      o += vertices * 12;
    }
    const index = new Uint32Array(buf, o, indices);
    o += indices * 4;
    out.push({ position, normal, index, color: hasColor ? color : undefined, plate: plate >= 0 ? plate : undefined });
  }
  return out;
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
    if (m.color) material.color = new Color().setRGB(m.color[0], m.color[1], m.color[2], SRGBColorSpace);
    const mesh = new Mesh(g, material);
    if (m.plate !== undefined) mesh.userData.plate = m.plate;
    group.add(mesh);
  }
  return group;
}
