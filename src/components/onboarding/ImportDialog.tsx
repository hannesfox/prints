import { Button } from "@/components/ui/button";
import { Dialog, DialogContent, DialogFooter, DialogHeader, DialogTitle } from "@/components/ui/dialog";
import { useStartImport } from "@/hooks/useImport";
import { useSettings } from "@/hooks/useSettings";
import { errorMessage } from "@/lib/errors";
import { useImportStore } from "@/store/import";
import { t } from "@/i18n/de";
import { ImportPanel } from "./ImportPanel";

/** Import nach einem Wechsel des Bibliotheksordners. */
export function ImportDialog() {
  const { dialogPreview, phase, closeDialog } = useImportStore();
  const { data: settings } = useSettings();
  const start = useStartImport();

  return (
    <Dialog
      open={dialogPreview !== null}
      onOpenChange={(open) => !open && phase !== "running" && closeDialog()}
    >
      <DialogContent className="sm:max-w-md" showCloseButton={phase !== "running"}>
        <DialogHeader>
          <DialogTitle>{t.importer.dialogTitle}</DialogTitle>
        </DialogHeader>
        <div className="text-sm text-muted-foreground">
          {dialogPreview && <ImportPanel preview={dialogPreview} />}
          {start.isError && (
            <p role="alert" className="mt-2 text-destructive">
              {errorMessage(start.error)}
            </p>
          )}
        </div>
        <DialogFooter>
          {phase === "finished" ? (
            <Button onClick={closeDialog}>{t.common.close}</Button>
          ) : (
            <>
              <Button variant="ghost" onClick={closeDialog} disabled={phase === "running"}>
                {t.importer.later}
              </Button>
              <Button
                disabled={phase === "running"}
                onClick={() =>
                  start.mutate({ subfoldersAsProjects: settings?.importSubfoldersAsProjects ?? true })
                }
              >
                {phase === "running" ? t.importer.running : t.importer.start}
              </Button>
            </>
          )}
        </DialogFooter>
      </DialogContent>
    </Dialog>
  );
}
