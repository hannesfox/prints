// Ein STEP-Worker für die ganze App; nach einer Minute ohne Arbeit beendet
// (das WASM-Modul belegt viel Speicher).
import type { MeshPayload, WorkerResponse } from "./meshPayload";

const IDLE_MS = 60_000;

let worker: Worker | null = null;
let nextId = 1;
let idleTimer: ReturnType<typeof setTimeout> | undefined;
const pending = new Map<number, { resolve: (m: MeshPayload[]) => void; reject: (e: Error) => void }>();

function fail(error: Error) {
  for (const p of pending.values()) p.reject(error);
  pending.clear();
  worker?.terminate();
  worker = null;
}

function getWorker(): Worker {
  if (worker) return worker;
  const w = new Worker(new URL("./step.worker.ts", import.meta.url), { type: "module" });
  w.onmessage = (ev: MessageEvent<WorkerResponse>) => {
    const msg = ev.data;
    const p = pending.get(msg.id);
    if (!p) return;
    pending.delete(msg.id);
    if (msg.ok) p.resolve(msg.meshes);
    else p.reject(new Error(msg.error));
    scheduleIdle();
  };
  w.onerror = (ev) => fail(new Error(ev.message || "STEP-Worker abgestürzt"));
  worker = w;
  return w;
}

function scheduleIdle() {
  clearTimeout(idleTimer);
  if (pending.size > 0) return;
  idleTimer = setTimeout(() => {
    if (pending.size === 0) {
      worker?.terminate();
      worker = null;
    }
  }, IDLE_MS);
}

/** Wandelt eine STEP-Datei im Worker in Dreiecksnetze um (Bytes werden übertragen). */
export function convertStep(bytes: ArrayBuffer): Promise<MeshPayload[]> {
  if (typeof Worker === "undefined") return Promise.reject(new Error("Web Worker nicht verfügbar"));
  clearTimeout(idleTimer);
  const id = nextId++;
  return new Promise((resolve, reject) => {
    pending.set(id, { resolve, reject });
    getWorker().postMessage({ id, bytes }, [bytes]);
  });
}
