import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { save } from "@tauri-apps/plugin-dialog";
import { toast } from "sonner";
import * as api from "@/api/commands";
import type { FileKind, VersionInfo } from "@/api/types";
import { errorMessage } from "@/lib/errors";
import { loadModel } from "@/three/loaders";
import { t } from "@/i18n/de";

export const useProject = (id: string | null) =>
  useQuery({ queryKey: ["project", id], queryFn: () => api.getProject(id as string), enabled: !!id });

export const useVersions = (fileId: string | null) =>
  useQuery({ queryKey: ["versions", fileId], queryFn: () => api.listVersions(fileId as string), enabled: !!fileId });

export const useVersionMeta = (versionId: string | null) =>
  useQuery({
    queryKey: ["meta", versionId],
    queryFn: () => api.getVersionMeta(versionId as string),
    enabled: !!versionId,
  });

export const useCompare = (a: string | null, b: string | null) =>
  useQuery({
    queryKey: ["compare", a, b],
    queryFn: () => api.compareVersions(a as string, b as string),
    enabled: !!a && !!b,
  });

/** Modell einer Version (eigener LRU-Cache in `loadModel`, hier nur kurz gehalten). */
export const useModel = (versionId: string | null, kind: FileKind | null, enabled = true) =>
  useQuery({
    queryKey: ["model", versionId],
    queryFn: () => loadModel(versionId as string, kind as FileKind),
    enabled: enabled && !!versionId && !!kind && kind !== "step",
    staleTime: Infinity,
    gcTime: 30_000,
    retry: false,
  });

function useInvalidateLibrary() {
  const qc = useQueryClient();
  return () => {
    for (const key of ["project", "versions", "projects", "libraryStatus", "meta", "compare"]) {
      void qc.invalidateQueries({ queryKey: [key] });
    }
  };
}

export function useRestoreVersion() {
  const invalidate = useInvalidateLibrary();
  return useMutation({
    mutationFn: (versionId: string) => api.restoreVersion(versionId),
    onSuccess: (v) => toast.success(t.versions.restored(v.number)),
    onError: (e) => toast.error(errorMessage(e)),
    onSettled: invalidate,
  });
}

export function useSetLabel() {
  const qc = useQueryClient();
  return useMutation({
    mutationFn: ({ versionId, label }: { versionId: string; label: string | null }) =>
      api.setVersionLabel(versionId, label),
    onError: (e) => toast.error(errorMessage(e)),
    onSettled: () => qc.invalidateQueries({ queryKey: ["versions"] }),
  });
}

export function useForgetFile() {
  const invalidate = useInvalidateLibrary();
  return useMutation({
    mutationFn: (fileId: string) => api.forgetMissingFile(fileId),
    onError: (e) => toast.error(errorMessage(e)),
    onSettled: invalidate,
  });
}

/** „Benchy.3mf“ + v2 → „Benchy_v2.3mf“ */
export function exportFileName(fileName: string, n: number): string {
  const base = fileName.split("/").pop() ?? fileName;
  const dot = base.lastIndexOf(".");
  return dot > 0 ? `${base.slice(0, dot)}_v${n}${base.slice(dot)}` : `${base}_v${n}`;
}

export function useExportVersion() {
  return useMutation({
    mutationFn: async ({ version, fileName }: { version: VersionInfo; fileName: string }) => {
      const target = await save({ title: t.versions.exportTitle, defaultPath: exportFileName(fileName, version.number) });
      if (!target) return false;
      await api.exportVersion(version.id, target);
      return true;
    },
    onSuccess: (done) => done && toast.success(t.versions.exported),
    onError: (e) => toast.error(errorMessage(e)),
  });
}
