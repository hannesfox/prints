import type { BackupReport } from "@/api/types";
import { useMutation, useQueryClient } from "@tanstack/react-query";
import { revealItemInDir } from "@tauri-apps/plugin-opener";
import { toast } from "sonner";
import * as api from "@/api/commands";
import { errorMessage } from "@/lib/errors";
import { formatBytes } from "@/lib/format";
import { fileManagerName } from "@/lib/platform";
import { useBackupStore } from "@/store/backup";
import { t } from "@/i18n";
import { queryKeys } from "./useSettings";

export function toastBackupDone(report: BackupReport) {
  toast.success(t.backup.done(formatBytes(report.size)), {
    description: report.path,
    action: { label: t.slicer.reveal(fileManagerName), onClick: () => void revealItemInDir(report.path) },
    duration: 10_000,
  });
}

/** Sicherung erstellen; Fortschritt kommt über `backup://progress` (useBackendEvents). */
export function useCreateBackup() {
  const qc = useQueryClient();
  return useMutation({
    mutationFn: (targetDir: string) => {
      useBackupStore.getState().setRunning(true);
      return api.createBackup(targetDir);
    },
    onSuccess: (report) => {
      void qc.invalidateQueries({ queryKey: queryKeys.settings });
      toastBackupDone(report);
    },
    onError: (e) => toast.error(t.backup.failed(errorMessage(e))),
    onSettled: () => useBackupStore.getState().setRunning(false),
  });
}
