// Laden von Modellen für den Viewer: Rohdaten vom Backend, Parsen mit den
// three.js-Loadern, Z-up → Y-up, auf das Druckbett stellen. LRU-Cache (5).
import { Box3, BufferGeometry, Group, LineSegments, type Material, Mesh, MeshStandardMaterial, type Object3D, Vector3 } from "three";
import { STLLoader } from "three/examples/jsm/loaders/STLLoader.js";
import { readModelBytes, readModelMesh, readToolpath } from "@/api/commands";
import type { FileKind } from "@/api/types";
import { decodeMeshBuffer, type MeshPayload, meshesToGroup } from "./meshPayload";
import { convertStep } from "./stepClient";
import { toolpathObject } from "./toolpath";

export interface LoadedModel {
  /** Normalisiert: Y-up, mittig, steht auf y = 0 (Einheit mm) */
  object: Object3D;
  triangles: number;
  /** Radius der Bounding-Sphere */
  radius: number;
  /** Mittelpunkt der Bounding-Box (nach dem Normalisieren) */
  center: Vector3;
  /** Plattennummern (nur 3MF mit mehr als einer Platte) */
  plates?: number[];
}

export class UnsupportedPreviewError extends Error {}
export class EmptyModelError extends Error {}

/** Ab hier kein Hover-Live-3D (CLAUDE.md 13.7). */
export const LARGE_TRIANGLES = 2_000_000;
const CACHE_SIZE = 5;

export const defaultMaterial = () =>
  new MeshStandardMaterial({ color: 0xa9b2bc, roughness: 0.55, metalness: 0.05 });

/** Flächen oder Druckbahnen: hat Geometrie und Material zum Freigeben. */
const isDrawable = (o: Object3D): o is Mesh | LineSegments => o instanceof Mesh || o instanceof LineSegments;

function countTriangles(obj: Object3D): number {
  let n = 0;
  obj.traverse((o) => {
    if (o instanceof Mesh) {
      const g = o.geometry as BufferGeometry;
      n += (g.index ? g.index.count : (g.getAttribute("position")?.count ?? 0)) / 3;
    }
  });
  return Math.round(n);
}

/** Z-up → Y-up und auf das Druckbett stellen. */
export function normalize(obj: Object3D): LoadedModel {
  const root = new Group();
  obj.rotation.x = -Math.PI / 2;
  root.add(obj);
  root.updateMatrixWorld(true);
  const box = new Box3().setFromObject(root);
  if (box.isEmpty()) throw new EmptyModelError("Modell enthält keine Geometrie");
  const center = box.getCenter(new Vector3());
  obj.position.sub(new Vector3(center.x, box.min.y, center.z));
  root.updateMatrixWorld(true);
  const size = box.getSize(new Vector3());
  return {
    object: root,
    triangles: countTriangles(root),
    radius: Math.max(size.length() / 2, 1),
    center: new Vector3(0, size.y / 2, 0),
  };
}

/** 3MF: Geometrie liest das Backend (schnell, kein Einfrieren der Oberfläche). */
export function modelFromMeshes(meshes: MeshPayload[]): LoadedModel {
  const model = normalize(meshesToGroup(meshes));
  const plates = [...new Set(meshes.map((m) => m.plate).filter((p): p is number => p !== undefined))].sort(
    (a, b) => a - b,
  );
  if (plates.length > 1) model.plates = plates;
  return model;
}

/** Holt und parst eine Version (3MF, OBJ und G-Code über das Backend, STL/STEP aus den Rohdaten). */
export async function fetchModel(versionId: string, kind: FileKind): Promise<LoadedModel> {
  if (kind === "3mf" || kind === "obj") return modelFromMeshes(decodeMeshBuffer(await readModelMesh(versionId)));
  if (kind === "gcode") return normalize(toolpathObject(await readToolpath(versionId)));
  return parseModel(await readModelBytes(versionId), kind);
}

/** Parst die Rohdaten einer Version. STEP wird im Worker umgewandelt (`bytes` danach unbrauchbar). */
export async function parseModel(bytes: ArrayBuffer, kind: FileKind): Promise<LoadedModel> {
  if (kind === "stl") {
    const geometry = new STLLoader().parse(bytes);
    // Viele Exporter schreiben Null-Normalen → immer aus der Geometrie berechnen.
    geometry.computeVertexNormals();
    return normalize(new Mesh(geometry, defaultMaterial()));
  }
  if (kind === "step") {
    return normalize(meshesToGroup(await convertStep(bytes)));
  }
  throw new UnsupportedPreviewError(kind);
}

/** Nur die Objekte einer Platte, neu eingepasst. Geometrie wird geteilt (nicht freigeben). */
export function plateModel(model: LoadedModel, plate: number): LoadedModel {
  const inner = model.object.children[0];
  const group = new Group();
  for (const c of inner?.children ?? []) {
    if (c.userData.plate === plate) group.add(c.clone());
  }
  return normalize(group);
}

export function disposeObject(obj: Object3D) {
  obj.traverse((o) => {
    if (isDrawable(o)) {
      (o.geometry as BufferGeometry).dispose();
      const mats: Material[] = Array.isArray(o.material) ? o.material : [o.material];
      mats.forEach((m) => m.dispose());
    }
  });
}

const cache = new Map<string, Promise<LoadedModel>>();

/** Lädt (oder liefert aus dem Cache) das Modell einer Version. */
export function loadModel(versionId: string, kind: FileKind): Promise<LoadedModel> {
  const hit = cache.get(versionId);
  if (hit) {
    cache.delete(versionId);
    cache.set(versionId, hit); // als zuletzt benutzt markieren
    return hit;
  }
  const p = fetchModel(versionId, kind);
  p.catch(() => cache.delete(versionId));
  cache.set(versionId, p);
  while (cache.size > CACHE_SIZE) {
    const [oldest, old] = cache.entries().next().value as [string, Promise<LoadedModel>];
    cache.delete(oldest);
    // Geometrie freigeben; wird sie noch angezeigt, lädt three sie bei Bedarf neu hoch.
    old.then((m) => disposeObject(m.object)).catch(() => undefined);
  }
  return p;
}

/** Eigene Kopie für einen Viewer: Geometrie geteilt, Materialien kopiert (Drahtgitter je Viewer). */
export function cloneForViewer(model: LoadedModel): Object3D {
  const copy = model.object.clone(true);
  copy.traverse((o) => {
    if (isDrawable(o)) {
      o.material = Array.isArray(o.material) ? o.material.map((m) => m.clone()) : o.material.clone();
    }
  });
  return copy;
}

export function disposeMaterials(obj: Object3D) {
  obj.traverse((o) => {
    if (isDrawable(o)) {
      const mats: Material[] = Array.isArray(o.material) ? o.material : [o.material];
      mats.forEach((m) => m.dispose());
    }
  });
}

export function setWireframe(obj: Object3D, on: boolean) {
  obj.traverse((o) => {
    if (o instanceof Mesh) {
      const mats = (Array.isArray(o.material) ? o.material : [o.material]) as (Material & { wireframe?: boolean })[];
      mats.forEach((m) => {
        if ("wireframe" in m) m.wireframe = on;
      });
    }
  });
}
