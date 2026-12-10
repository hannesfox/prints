import { create } from "zustand";
import type { ProjectSort } from "@/api/types";
import type { DatePreset } from "@/lib/dateRange";

export type SortChoice = ProjectSort | "auto";
type ListKey = "tags" | "printers" | "filaments" | "slicers";

interface SearchState {
  text: string;
  tags: string[];
  printers: string[];
  filaments: string[];
  slicers: string[];
  datePreset: DatePreset;
  customFrom: string;
  customTo: string;
  sort: SortChoice;
  setText: (text: string) => void;
  toggle: (key: ListKey, value: string) => void;
  setDatePreset: (p: DatePreset) => void;
  setCustom: (from: string, to: string) => void;
  setSort: (s: SortChoice) => void;
  reset: () => void;
}

const empty = {
  text: "",
  tags: [] as string[],
  printers: [] as string[],
  filaments: [] as string[],
  slicers: [] as string[],
  datePreset: "all" as DatePreset,
  customFrom: "",
  customTo: "",
};

export const useSearchStore = create<SearchState>((set) => ({
  ...empty,
  sort: "auto",
  setText: (text) => set({ text }),
  toggle: (key, value) =>
    set((s) => ({ [key]: s[key].includes(value) ? s[key].filter((v) => v !== value) : [...s[key], value] })),
  setDatePreset: (datePreset) => set({ datePreset }),
  setCustom: (customFrom, customTo) => set({ customFrom, customTo }),
  setSort: (sort) => set({ sort }),
  // Sortierung ist eine Ansichtswahl, kein Filter → bleibt erhalten
  reset: () => set(empty),
}));

/** Ist irgendein Filter (außer Sortierung) aktiv? */
export function hasActiveFilters(s: Pick<SearchState, keyof typeof empty>): boolean {
  return (
    s.text.trim() !== "" ||
    s.tags.length + s.printers.length + s.filaments.length + s.slicers.length > 0 ||
    s.datePreset !== "all"
  );
}
