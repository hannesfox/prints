import { lazy, Suspense } from "react";
import { Dialog, DialogContent, DialogDescription, DialogTitle } from "@/components/ui/dialog";
import type { ProjectRef } from "@/store/actions";
import { t } from "@/i18n/de";

// three.js erst laden, wenn die Vorschau geöffnet wird.
const ModelViewer = lazy(() => import("@/components/detail/ModelViewer").then((m) => ({ default: m.ModelViewer })));

/** Schnellvorschau wie Quick Look: Leertaste öffnet und schließt. */
export function QuickLook({ project, onClose }: { project: ProjectRef; onClose: () => void }) {
  return (
    <Dialog open onOpenChange={(o) => !o && onClose()}>
      <DialogContent
        className="flex h-[75vh] flex-col gap-2 p-3 sm:max-w-4xl"
        onKeyDown={(e) => {
          if (e.key === " ") {
            e.preventDefault();
            onClose();
          }
        }}
      >
        <DialogTitle className="truncate px-1 text-sm">{project.name}</DialogTitle>
        <DialogDescription className="sr-only">{t.project.quickLookHint}</DialogDescription>
        <div className="min-h-0 flex-1 overflow-hidden rounded-lg bg-muted/40">
          <Suspense fallback={null}>
            <ModelViewer versionId={project.coverVersionId ?? null} kind={project.coverKind ?? null} />
          </Suspense>
        </div>
      </DialogContent>
    </Dialog>
  );
}
