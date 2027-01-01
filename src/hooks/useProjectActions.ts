import { useMutation, useQueryClient } from "@tanstack/react-query";
import { toast } from "sonner";
import * as api from "@/api/commands";
import type { DeleteMode, ProjectDetail, SlicerInfo } from "@/api/types";
import { errorMessage } from "@/lib/errors";
import { defaultSlicerFor } from "@/lib/slicers";
import { useDetailStore } from "@/store/detail";
import { t } from "@/i18n";
import { queryKeys } from "./useSettings";

const LIBRARY_KEYS = ["projects", "project", "facets", "libraryStatus", "versions", "storage", "ignored", "trash", "statistics"];

function useInvalidateLibrary() {
  const qc = useQueryClient();
  return () => LIBRARY_KEYS.forEach((key) => void qc.invalidateQueries({ queryKey: [key] }));
}

export function useRenameProject() {
  const invalidate = useInvalidateLibrary();
  return useMutation({
    mutationFn: ({ id, name }: { id: string; name: string }) => api.renameProject(id, name),
    onSuccess: (folder) => toast.success(t.project.renamed(folder)),
    onError: (e) => toast.error(errorMessage(e)),
    onSettled: invalidate,
  });
}

export function useDeleteProject() {
  const invalidate = useInvalidateLibrary();
  return useMutation({
    mutationFn: ({ id, mode }: { id: string; name: string; mode: DeleteMode }) => api.deleteProject(id, mode),
    onSuccess: (_, { id, name, mode }) => {
      if (useDetailStore.getState().projectId === id) useDetailStore.getState().close();
      toast.success(mode === "move_to_trash" ? t.project.deleted(name) : t.project.removed(name));
    },
    onError: (e) => toast.error(errorMessage(e)),
    onSettled: invalidate,
  });
}

/** Coverdatei eines Projekts im Standard-Slicer ihres Typs öffnen (Raster, Cmd/Strg+O). */
export function useOpenProjectInSlicer() {
  const qc = useQueryClient();
  return useMutation({
    mutationFn: async (projectId: string): Promise<SlicerInfo> => {
      const project = await qc.fetchQuery<ProjectDetail>({
        queryKey: ["project", projectId],
        queryFn: () => api.getProject(projectId),
      });
      const file =
        project.files.find((f) => f.id === project.coverFileId && !f.missing) ?? project.files.find((f) => !f.missing);
      if (!file) throw new Error(t.project.noFile);
      const [slicers, settings] = await Promise.all([
        qc.fetchQuery({ queryKey: ["slicers"], queryFn: () => api.listSlicers(), staleTime: Infinity }),
        qc.fetchQuery({ queryKey: queryKeys.settings, queryFn: api.getSettings }),
      ]);
      const slicer = defaultSlicerFor(file.kind, slicers, settings.defaultSlicers);
      if (!slicer) throw new Error(t.slicer.noSlicer);
      await api.openInSlicer(file.id, slicer.id);
      return slicer;
    },
    onSuccess: (slicer) => toast.success(t.slicer.opened(slicer.name)),
    onError: (e) => toast.error(errorMessage(e)),
  });
}
