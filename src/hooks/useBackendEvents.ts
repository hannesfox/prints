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
  onBackupProgress,
  onTrayOpenProject,
} from "@/api/events";
import { useBackupStore } from "@/store/backup";
import { useDetailStore } from "@/store/detail";
import { useUiStore } from "@/store/ui";
import { useImportStore } from "@/store/import";
import { t } from "@/i18n";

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
        for (const key of ["projects", "project", "versions", "meta", "compare", "facets", "duplicates", "thumbnail"]) {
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
      onNewVersion((p) => toast.success(t.watcher.newVersion(p.fileName, p.number))),
      onNewProject((p) => toast.success(t.watcher.newProject(p.name))),
      onWatcherError((p) => toast.error(p.message)),
      onLibraryChanged(refresh),
      onBackupProgress((p) => useBackupStore.getState().setProgress(p.done, p.total)),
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
