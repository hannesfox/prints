import { useEffect } from "react";
import { useQueryClient } from "@tanstack/react-query";
import { toast } from "sonner";
import {
  onImportFinished,
  onImportProgress,
  onLibraryChanged,
  onNewProject,
  onNewVersion,
  onWatcherError,
  onBackupFailed,
  onBackupFinished,
  onBackupProgress,
  onTrayOpenProject,
} from "@/api/events";
import { useBackupStore } from "@/store/backup";
import { useDetailStore } from "@/store/detail";
import { useUiStore } from "@/store/ui";
import { useImportStore } from "@/store/import";
import { errorMessage } from "@/lib/errors";
import { t } from "@/i18n";
import { toastBackupDone } from "./useBackup";
import { queryKeys } from "./useSettings";
import { splitVersion } from "./useSplitVersion";

/** Backend-Events einmalig in der App-Wurzel abonnieren. */
export function useBackendEvents() {
  const qc = useQueryClient();

  useEffect(() => {
    // Viele Änderungen kurz hintereinander (Import, Analyse) → einmal neu laden.
    let timer: ReturnType<typeof setTimeout> | undefined;
    const refresh = () => {
      clearTimeout(timer);
      timer = setTimeout(() => {
        void qc.invalidateQueries({ queryKey: ["libraryStatus"] });
        for (const key of ["projects", "project", "versions", "meta", "compare", "facets", "duplicates", "thumbnail", "trash", "statistics", "ignored"]) {
          void qc.invalidateQueries({ queryKey: [key] });
        }
      }, 250);
    };
    const subs = [
      onImportProgress((p) => useImportStore.getState().setProgress(p)),
      onImportFinished((r) => {
        useImportStore.getState().finished(r);
        if (r.errors.length > 0) toast.warning(t.importer.finishedWithErrors(r.errors.length));
        else toast.success(t.importer.finishedToast(r.imported, r.updated));
      }),
      onNewVersion((p) => {
        const id = p.matchedVersionId;
        toast.success(
          t.watcher.newVersion(p.fileName, p.number),
          // Nur über den Namen zugeordnet: kann ein anderes Modell sein.
          id ? { duration: 12_000, action: { label: t.split.action, onClick: () => void splitVersion(qc, id) } } : undefined,
        );
      }),
      onNewProject((p) => toast.success(t.watcher.newProject(p.name))),
      onWatcherError((p) => toast.error(p.message)),
      onLibraryChanged(refresh),
      onBackupProgress((p) => {
        const store = useBackupStore.getState();
        if (!store.running) store.setRunning(true); // automatische Sicherung
        store.setProgress(p.done, p.total);
      }),
      onBackupFinished((r) => {
        useBackupStore.getState().setRunning(false);
        void qc.invalidateQueries({ queryKey: queryKeys.settings });
        toastBackupDone(r);
      }),
      onBackupFailed((e) => {
        useBackupStore.getState().setRunning(false);
        toast.error(t.backup.failed(errorMessage(e)));
      }),
      onTrayOpenProject((p) => {
        useUiStore.getState().setSettingsOpen(false);
        useDetailStore.getState().open(p.projectId);
      }),
    ];
    return () => {
      clearTimeout(timer);
      subs.forEach((p) => p.then((unlisten) => unlisten()));
    };
  }, [qc]);
}
