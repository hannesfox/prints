import { create } from "zustand";

interface BackupState {
  running: boolean;
  /** 0–100 */
  percent: number;
  setRunning: (running: boolean) => void;
  setProgress: (done: number, total: number) => void;
}

export const useBackupStore = create<BackupState>((set) => ({
  running: false,
  percent: 0,
  setRunning: (running) => set({ running, percent: 0 }),
  setProgress: (done, total) => set({ percent: total > 0 ? Math.min(100, Math.floor((done / total) * 100)) : 0 }),
}));
