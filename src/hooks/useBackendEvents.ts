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
} from "@/api/events";
import { useImportStore } from "@/store/import";
import { t } from "@/i18n/de";

/** Backend-Events einmalig in der App-Wurzel abonnieren. */
export function useBackendEvents() {
  const qc = useQueryClient();

  useEffect(() => {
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
      // Ab M5 feiner: nur betroffene Projekte invalidieren.
      onLibraryChanged(() => qc.invalidateQueries({ queryKey: ["libraryStatus"] })),
    ];
    return () => {
      subs.forEach((p) => p.then((unlisten) => unlisten()));
    };
  }, [qc]);
}
