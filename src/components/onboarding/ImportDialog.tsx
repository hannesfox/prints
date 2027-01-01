import { useMutation } from "@tanstack/react-query";
import { Button } from "@/components/ui/button";
import { Dialog, DialogContent, DialogFooter, DialogHeader, DialogTitle } from "@/components/ui/dialog";
import { useStartImport } from "@/hooks/useImport";
import { leaveLibrary } from "@/hooks/useLibraries";
import { useSetLibraryPath, useSettings } from "@/hooks/useSettings";
import { errorMessage } from "@/lib/errors";
import { useImportStore } from "@/store/import";
import { t } from "@/i18n";
import { ImportPanel } from "./ImportPanel";

/** Ordnerwechsel: Vorschau → Bestätigen → Bibliothek öffnen und einlesen. */
export function ImportDialog() {
  const { dialogPreview, phase, closeDialog } = useImportStore();
  const { data: settings } = useSettings();
  const setPath = useSetLibraryPath();
  const start = useStartImport();

  const confirm = useMutation({
    mutationFn: async (path: string) => {
      leaveLibrary();
      await setPath.mutateAsync({ path });
      await start.mutateAsync({
        subfoldersAsProjects: settings?.importSubfoldersAsProjects ?? true,
        skipRecent: false,
      });
    },
  });
  const busy = phase === "running" || confirm.isPending;

  return (
    <Dialog open={dialogPreview !== null} onOpenChange={(open) => !open && !busy && closeDialog()}>
      <DialogContent className="sm:max-w-md" showCloseButton={!busy}>
        <DialogHeader>
          <DialogTitle>{t.importer.dialogTitle}</DialogTitle>
        </DialogHeader>
        <div className="space-y-3 text-sm text-muted-foreground">
          {dialogPreview && <ImportPanel preview={dialogPreview} />}
          {phase === "idle" && <p className="text-xs">{t.importer.switchHint}</p>}
          {confirm.isError && (
            <p role="alert" className="text-destructive">
              {errorMessage(confirm.error)}
            </p>
          )}
        </div>
        <DialogFooter>
          {phase === "finished" ? (
            <Button onClick={closeDialog}>{t.common.close}</Button>
          ) : (
            <>
              <Button variant="ghost" onClick={closeDialog} disabled={busy}>
                {t.common.cancel}
              </Button>
              <Button disabled={busy || !dialogPreview} onClick={() => dialogPreview && confirm.mutate(dialogPreview.libraryPath)}>
                {busy ? t.importer.running : t.importer.switchAndImport}
              </Button>
            </>
          )}
        </DialogFooter>
      </DialogContent>
    </Dialog>
  );
}
