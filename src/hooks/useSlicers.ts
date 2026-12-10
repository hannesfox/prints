import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { open } from "@tauri-apps/plugin-dialog";
import { toast } from "sonner";
import * as api from "@/api/commands";
import type { FileKind, SlicerInfo } from "@/api/types";
import { errorMessage } from "@/lib/errors";
import { defaultSlicerFor, nameFromPath } from "@/lib/slicers";
import { t } from "@/i18n/de";
import { queryKeys, useSettings } from "./useSettings";

export const useSlicers = () => useQuery({ queryKey: ["slicers"], queryFn: () => api.listSlicers(), staleTime: Infinity });

/** Slicer-Liste + Standard für einen Dateityp. */
export function useDefaultSlicer(kind: FileKind | null) {
  const { data: slicers = [] } = useSlicers();
  const { data: settings } = useSettings();
  const preferred = kind ? defaultSlicerFor(kind, slicers, settings?.defaultSlicers ?? {}) : null;
  return { slicers, preferred };
}

export function useRescanSlicers() {
  const qc = useQueryClient();
  return useMutation({
    mutationFn: () => api.listSlicers(true),
    onSuccess: (list) => qc.setQueryData(["slicers"], list),
  });
}

export function useAddCustomSlicer() {
  const qc = useQueryClient();
  return useMutation({
    mutationFn: async () => {
      const path = await open({ multiple: false, directory: false, title: t.slicer.addTitle });
      if (typeof path !== "string") return null;
      return api.addCustomSlicer(path, nameFromPath(path));
    },
    onError: (e) => toast.error(errorMessage(e)),
    onSettled: () => {
      void qc.invalidateQueries({ queryKey: ["slicers"] });
      void qc.invalidateQueries({ queryKey: queryKeys.settings });
    },
  });
}

export function useRemoveSlicer() {
  const qc = useQueryClient();
  return useMutation({
    mutationFn: (id: string) => api.removeSlicer(id),
    onError: (e) => toast.error(errorMessage(e)),
    onSettled: () => {
      void qc.invalidateQueries({ queryKey: ["slicers"] });
      void qc.invalidateQueries({ queryKey: queryKeys.settings });
    },
  });
}

/** Arbeitskopie im Slicer öffnen (Speichern dort → neue Version über den Watcher). */
export function useOpenInSlicer() {
  return useMutation({
    mutationFn: ({ fileId, slicer }: { fileId: string; slicer: SlicerInfo }) => api.openInSlicer(fileId, slicer.id),
    onSuccess: (_, { slicer }) => toast.success(t.slicer.opened(slicer.name)),
    onError: (e) => toast.error(errorMessage(e)),
  });
}

/** Kopie einer älteren Version öffnen (nicht versioniert). */
export function useOpenVersionInSlicer() {
  return useMutation({
    mutationFn: ({ versionId, slicer }: { versionId: string; number: number; slicer: SlicerInfo }) =>
      api.openVersionInSlicer(versionId, slicer.id),
    onSuccess: (_, { number, slicer }) => toast.info(t.slicer.openedVersion(number, slicer.name)),
    onError: (e) => toast.error(errorMessage(e)),
  });
}

export function useReveal() {
  return useMutation({
    mutationFn: api.revealInFileManager,
    onError: (e) => toast.error(errorMessage(e)),
  });
}
