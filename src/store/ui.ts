import { create } from "zustand";
import { createJSONStorage, persist } from "zustand/middleware";
import type { FileKind } from "@/api/types";

export type LibraryFilter = "all" | "favorites" | "recent";
export type GroupBy = "created" | "updated";

export const MIN_COLUMNS = 3;
export const MAX_COLUMNS = 10;

export const clampColumns = (n: number) => Math.min(MAX_COLUMNS, Math.max(MIN_COLUMNS, Math.round(n)));

interface UiState {
  sidebarCollapsed: boolean;
  settingsOpen: boolean;
  filter: LibraryFilter;
  kinds: FileKind[];
  columns: number;
  groupBy: GroupBy;
  /** Projekt mit Hover-Live-3D (höchstens eins) */
  hoverId: string | null;
  setHoverId: (id: string | null) => void;
  /** Per Tastatur/Klick ausgewählte Kachel */
  selectedId: string | null;
  setSelectedId: (id: string | null) => void;
  toggleSidebar: () => void;
  setSettingsOpen: (open: boolean) => void;
  setFilter: (filter: LibraryFilter) => void;
  toggleKind: (kind: FileKind) => void;
  setColumns: (columns: number) => void;
  setGroupBy: (groupBy: GroupBy) => void;
}

export const useUiStore = create<UiState>()(
  persist(
    (set) => ({
      sidebarCollapsed: false,
      settingsOpen: false,
      filter: "all",
      kinds: [],
      columns: 5,
      groupBy: "created",
      hoverId: null,
      setHoverId: (hoverId) => set({ hoverId }),
      selectedId: null,
      setSelectedId: (selectedId) => set({ selectedId }),
      toggleSidebar: () => set((s) => ({ sidebarCollapsed: !s.sidebarCollapsed })),
      setSettingsOpen: (settingsOpen) => set({ settingsOpen }),
      setFilter: (filter) => set({ filter }),
      toggleKind: (kind) =>
        set((s) => ({ kinds: s.kinds.includes(kind) ? s.kinds.filter((k) => k !== kind) : [...s.kinds, kind] })),
      setColumns: (columns) => set({ columns: clampColumns(columns) }),
      setGroupBy: (groupBy) => set({ groupBy }),
    }),
    {
      name: "printvault-ui",
      storage: createJSONStorage(() => localStorage),
      // Nur Ansichtsvorlieben merken, keine Dialog-/Filterzustände.
      partialize: (s) => ({ columns: s.columns, groupBy: s.groupBy, sidebarCollapsed: s.sidebarCollapsed }),
    },
  ),
);
