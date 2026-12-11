import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { toast } from "sonner";
import * as api from "@/api/commands";
import { errorMessage } from "@/lib/errors";
import { formatBytes } from "@/lib/format";
import { t } from "@/i18n/de";

export const useStorageStats = () => useQuery({ queryKey: ["storage"], queryFn: api.historyStorageStats });

export const useIgnoredFolders = () => useQuery({ queryKey: ["ignored"], queryFn: api.listIgnoredFolders });

export function useRunGc() {
  const qc = useQueryClient();
  return useMutation({
    mutationFn: api.runGc,
    onSuccess: (r) => toast.success(t.storage.gcDone(r.removedBlobs, formatBytes(r.freedBytes))),
    onError: (e) => toast.error(errorMessage(e)),
    onSettled: () => {
      for (const key of ["storage", "versions", "projects", "project"]) void qc.invalidateQueries({ queryKey: [key] });
    },
  });
}

export function useVerifyLibrary() {
  return useMutation({ mutationFn: api.verifyLibrary, onError: (e) => toast.error(errorMessage(e)) });
}

export function useAdoptWorkingCopy() {
  const qc = useQueryClient();
  return useMutation({
    mutationFn: (fileId: string) => api.adoptWorkingCopy(fileId),
    onSuccess: () => toast.success(t.storage.adopted),
    onError: (e) => toast.error(errorMessage(e)),
    onSettled: () => void qc.invalidateQueries({ queryKey: ["storage"] }),
  });
}

export function useUnignoreFolder() {
  const qc = useQueryClient();
  return useMutation({
    mutationFn: (folder: string) => api.unignoreFolder(folder),
    onError: (e) => toast.error(errorMessage(e)),
    onSettled: () => void qc.invalidateQueries({ queryKey: ["ignored"] }),
  });
}

export function useOpenLogs() {
  return useMutation({ mutationFn: api.openLogs, onError: (e) => toast.error(errorMessage(e)) });
}
