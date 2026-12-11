// Platten in 3MF-Projekten von Bambu Studio / OrcaSlicer: welche Build-Einträge
// liegen auf welcher Platte? (`Metadata/model_settings.config`)
import { unzipSync } from "three/examples/jsm/libs/fflate.module.js";

const MODEL = "3D/3dmodel.model";
const SETTINGS = "Metadata/model_settings.config";

/** objectid der Build-Einträge in Dokumentreihenfolge (= Reihenfolge im ThreeMFLoader). */
export function buildObjectIds(modelXml: string): string[] {
  const doc = new DOMParser().parseFromString(modelXml, "application/xml");
  const build = doc.getElementsByTagName("build")[0];
  if (!build) return [];
  return Array.from(build.getElementsByTagName("item")).map((i) => i.getAttribute("objectid") ?? "");
}

/** Plattennummern je object_id, in der Reihenfolge der Instanzen. */
export function platesByObject(settingsXml: string): Map<string, number[]> {
  const doc = new DOMParser().parseFromString(settingsXml, "application/xml");
  const map = new Map<string, number[]>();
  for (const plate of Array.from(doc.getElementsByTagName("plate"))) {
    const meta = (el: Element, key: string) =>
      Array.from(el.children).find((c) => c.tagName === "metadata" && c.getAttribute("key") === key)?.getAttribute("value");
    const id = Number(meta(plate, "plater_id"));
    if (!Number.isFinite(id)) continue;
    for (const inst of Array.from(plate.getElementsByTagName("model_instance"))) {
      const obj = meta(inst, "object_id");
      if (!obj) continue;
      map.set(obj, [...(map.get(obj) ?? []), id]);
    }
  }
  return map;
}

/** Plattennummer je Build-Eintrag (null = unbekannt). Gleiche Objekte auf mehreren Platten werden der Reihe nach verteilt. */
export function assignPlates(buildIds: string[], byObject: Map<string, number[]>): (number | null)[] {
  const used = new Map<string, number>();
  return buildIds.map((id) => {
    const plates = byObject.get(id);
    if (!plates || plates.length === 0) return null;
    const n = used.get(id) ?? 0;
    used.set(id, n + 1);
    return plates[Math.min(n, plates.length - 1)];
  });
}

/** Liest die Zuordnung aus der 3MF-Datei; ohne Plattenangaben `null`. Liest nur die zwei kleinen Einträge. */
export function readPlateAssignment(bytes: ArrayBuffer): (number | null)[] | null {
  try {
    const files = unzipSync(new Uint8Array(bytes), { filter: (f) => f.name === MODEL || f.name === SETTINGS });
    const model = files[MODEL];
    const settings = files[SETTINGS];
    if (!model || !settings) return null;
    const dec = new TextDecoder();
    const plates = assignPlates(buildObjectIds(dec.decode(model)), platesByObject(dec.decode(settings)));
    return plates.some((p) => p !== null) ? plates : null;
  } catch {
    return null;
  }
}
