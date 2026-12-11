import { useId, useState } from "react";
import type { DeleteMode } from "@/api/types";
import { Button } from "@/components/ui/button";
import { Dialog, DialogContent, DialogDescription, DialogFooter, DialogHeader, DialogTitle } from "@/components/ui/dialog";
import { useDeleteProject } from "@/hooks/useProjectActions";
import { cn } from "@/lib/utils";
import type { ProjectRef } from "@/store/actions";
import { t } from "@/i18n/de";

const OPTIONS: { mode: DeleteMode; label: string; hint: string }[] = [
  { mode: "move_to_trash", label: t.project.deleteTrash, hint: t.project.deleteTrashHint },
  { mode: "library_only", label: t.project.deleteLibraryOnly, hint: t.project.deleteLibraryOnlyHint },
];

export function DeleteDialog({ project, onClose }: { project: ProjectRef; onClose: () => void }) {
  const [mode, setMode] = useState<DeleteMode>("move_to_trash");
  const del = useDeleteProject();
  const name = useId();
  return (
    <Dialog open onOpenChange={(o) => !o && onClose()}>
      <DialogContent className="sm:max-w-md">
        <DialogHeader>
          <DialogTitle>{t.project.deleteTitle(project.name)}</DialogTitle>
          <DialogDescription>{t.project.deleteHistory}</DialogDescription>
        </DialogHeader>
        <fieldset className="grid gap-2">
          {OPTIONS.map((o) => (
            <label
              key={o.mode}
              className={cn(
                "flex cursor-pointer gap-3 rounded-lg border p-3 text-sm transition-colors",
                mode === o.mode ? "border-primary bg-primary/5" : "hover:bg-muted/50",
              )}
            >
              <input
                type="radio"
                name={name}
                className="mt-0.5 accent-primary"
                checked={mode === o.mode}
                onChange={() => setMode(o.mode)}
              />
              <span className="grid gap-0.5">
                <span className="font-medium">{o.label}</span>
                <span className="text-xs text-muted-foreground">{o.hint}</span>
              </span>
            </label>
          ))}
        </fieldset>
        <DialogFooter>
          <Button variant="ghost" onClick={onClose}>
            {t.common.cancel}
          </Button>
          <Button
            variant="destructive"
            disabled={del.isPending}
            onClick={() => del.mutate({ id: project.id, name: project.name, mode }, { onSettled: onClose })}
          >
            {t.project.deleteConfirm}
          </Button>
        </DialogFooter>
      </DialogContent>
    </Dialog>
  );
}
