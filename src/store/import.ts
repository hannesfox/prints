import { create } from "zustand";
import type { ImportPreview, ImportProgress, ImportReport } from "@/api/types";

type Phase = "idle" | "running" | "finished";

interface ImportState {
  phase: Phase;
  progress: ImportProgress | null;
  report: ImportReport | null;
  /** Vorschau für den Import-Dialog nach einem Ordnerwechsel (null = geschlossen). */
  dialogPreview: ImportPreview | null;
  started: () => void;
  setProgress: (p: ImportProgress) => void;
  finished: (r: ImportReport) => void;
  reset: () => void;
  openDialog: (preview: ImportPreview) => void;
  closeDialog: () => void;
}

export const useImportStore = create<ImportState>((set) => ({
  phase: "idle",
  progress: null,
  report: null,
  dialogPreview: null,
  started: () => set({ phase: "running", progress: null, report: null }),
  setProgress: (progress) => set({ phase: "running", progress }),
  finished: (report) => set({ phase: "finished", report }),
  reset: () => set({ phase: "idle", progress: null, report: null }),
  openDialog: (dialogPreview) => set({ dialogPreview, phase: "idle", progress: null, report: null }),
  closeDialog: () => set({ dialogPreview: null }),
}));

/** Fortschritt in Prozent (0–100). */
export function progressPercent(p: ImportProgress | null): number {
  if (!p || p.total === 0) return 0;
  return Math.min(100, Math.round((p.done / p.total) * 100));
}
