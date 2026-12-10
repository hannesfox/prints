import { create } from "zustand";

export type ViewPreset = "front" | "top" | "iso";

interface DetailState {
  /** Geöffnetes Projekt (null = Bibliotheksraster) */
  projectId: string | null;
  fileId: string | null;
  /** Angezeigte Version (null = HEAD) */
  versionId: string | null;
  /** Zum Vergleich markierte Versionen (max. 2) */
  compareIds: string[];
  comparing: boolean;
  open: (projectId: string) => void;
  close: () => void;
  selectFile: (fileId: string) => void;
  selectVersion: (versionId: string | null) => void;
  toggleCompare: (versionId: string) => void;
  setComparing: (on: boolean) => void;
}

const reset = { fileId: null, versionId: null, compareIds: [], comparing: false };

export const useDetailStore = create<DetailState>((set) => ({
  projectId: null,
  ...reset,
  open: (projectId) => set({ projectId, ...reset }),
  close: () => set({ projectId: null, ...reset }),
  selectFile: (fileId) => set((s) => (s.fileId === fileId ? s : { fileId, versionId: null, compareIds: [], comparing: false })),
  selectVersion: (versionId) => set({ versionId }),
  toggleCompare: (id) =>
    set((s) => ({
      compareIds: s.compareIds.includes(id) ? s.compareIds.filter((x) => x !== id) : [...s.compareIds, id].slice(-2),
    })),
  setComparing: (comparing) => set((s) => ({ comparing: comparing && s.compareIds.length === 2 })),
}));
