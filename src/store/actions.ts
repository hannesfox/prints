import { create } from "zustand";
import type { ProjectSummary } from "@/api/types";

/** Ziel eines Projektdialogs (Umbenennen, Tags, Löschen, Schnellvorschau). */
export type ProjectRef = Pick<ProjectSummary, "id" | "name"> &
  Partial<Pick<ProjectSummary, "coverVersionId" | "coverKind">>;

type Dialog = "rename" | "tags" | "delete" | "quickLook";

interface ActionState {
  dialog: Dialog | null;
  project: ProjectRef | null;
  openDialog: (dialog: Dialog, project: ProjectRef) => void;
  closeDialog: () => void;
}

export const useActionStore = create<ActionState>()((set) => ({
  dialog: null,
  project: null,
  openDialog: (dialog, project) => set({ dialog, project }),
  closeDialog: () => set({ dialog: null }),
}));
