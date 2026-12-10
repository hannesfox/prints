import { create } from "zustand";

export type LibraryFilter = "all" | "favorites" | "recent";

interface UiState {
  sidebarCollapsed: boolean;
  settingsOpen: boolean;
  filter: LibraryFilter;
  toggleSidebar: () => void;
  setSettingsOpen: (open: boolean) => void;
  setFilter: (filter: LibraryFilter) => void;
}

export const useUiStore = create<UiState>((set) => ({
  sidebarCollapsed: false,
  settingsOpen: false,
  filter: "all",
  toggleSidebar: () => set((s) => ({ sidebarCollapsed: !s.sidebarCollapsed })),
  setSettingsOpen: (settingsOpen) => set({ settingsOpen }),
  setFilter: (filter) => set({ filter }),
}));
