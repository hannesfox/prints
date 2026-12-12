import { create } from "zustand";
import * as updater from "@/api/updater";
import type { DownloadProgress, Update } from "@/api/updater";
import { errorMessage } from "@/lib/errors";

export type UpdatePhase = "idle" | "checking" | "upToDate" | "available" | "downloading" | "restarting" | "error";

interface UpdaterState {
  phase: UpdatePhase;
  update: Update | null;
  progress: DownloadProgress | null;
  error: string | null;
  /** Prüft auf ein Update. Gibt das gefundene Update zurück (oder null). */
  check: () => Promise<Update | null>;
  /** Lädt und installiert das gefundene Update und startet die App neu. */
  install: () => Promise<void>;
  reset: () => void;
}

export const useUpdaterStore = create<UpdaterState>((set, get) => ({
  phase: "idle",
  update: null,
  progress: null,
  error: null,
  check: async () => {
    const { phase } = get();
    if (phase === "checking" || phase === "downloading" || phase === "restarting") return get().update;
    set({ phase: "checking", error: null });
    try {
      const update = await updater.checkForUpdate();
      set({ phase: update ? "available" : "upToDate", update });
      return update;
    } catch (e) {
      set({ phase: "error", error: errorMessage(e) });
      return null;
    }
  },
  install: async () => {
    const { update, phase } = get();
    if (!update || phase === "downloading" || phase === "restarting") return;
    set({ phase: "downloading", progress: { downloaded: 0, total: null }, error: null });
    try {
      await updater.downloadAndInstall(update, (progress) => set({ progress }));
      set({ phase: "restarting" });
      await updater.restartApp();
    } catch (e) {
      // Update bleibt erhalten, damit „Erneut versuchen“ möglich ist.
      set({ phase: "error", error: errorMessage(e), progress: null });
    }
  },
  reset: () => set({ phase: "idle", update: null, progress: null, error: null }),
}));

/** Download-Fortschritt in Prozent; null, wenn die Gesamtgröße unbekannt ist. */
export function downloadPercent(p: DownloadProgress | null): number | null {
  if (!p || !p.total) return null;
  return Math.min(100, Math.round((p.downloaded / p.total) * 100));
}
