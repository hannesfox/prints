// STEP → Dreiecksnetze mit occt-import-js (OpenCascade als WASM), im Worker.
import occtimportjs, { type Occt } from "occt-import-js";
import wasmUrl from "occt-import-js/dist/occt-import-js.wasm?url";
import { type MeshPayload, transferables, type WorkerRequest, type WorkerResponse } from "./meshPayload";

let occt: Promise<Occt> | null = null;
const init = () => (occt ??= occtimportjs({ locateFile: () => wasmUrl }));

const post = (msg: WorkerResponse, transfer: ArrayBuffer[] = []) =>
  (self as unknown as { postMessage: (m: unknown, t: ArrayBuffer[]) => void }).postMessage(msg, transfer);

self.onmessage = async (ev: MessageEvent<WorkerRequest>) => {
  const { id, bytes } = ev.data;
  try {
    const lib = await init();
    const result = lib.ReadStepFile(new Uint8Array(bytes), {
      linearUnit: "millimeter",
      linearDeflectionType: "bounding_box_ratio",
      linearDeflection: 0.0005,
      angularDeflection: 0.1, // ≈ 6° – gröber gibt Streifen an Rundungen und Senkungen
    });
    if (!result.success) throw new Error("STEP-Datei konnte nicht gelesen werden");
    const meshes: MeshPayload[] = result.meshes.map((m) => ({
      position: Float32Array.from(m.attributes.position.array),
      normal: m.attributes.normal ? Float32Array.from(m.attributes.normal.array) : undefined,
      index: m.index ? Uint32Array.from(m.index.array) : undefined,
      color: m.color,
    }));
    post({ id, ok: true, meshes }, transferables(meshes));
  } catch (e) {
    post({ id, ok: false, error: e instanceof Error ? e.message : String(e) });
  }
};
