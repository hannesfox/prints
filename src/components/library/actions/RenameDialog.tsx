import { useState } from "react";
import { Button } from "@/components/ui/button";
import { Dialog, DialogContent, DialogDescription, DialogFooter, DialogHeader, DialogTitle } from "@/components/ui/dialog";
import { Input } from "@/components/ui/input";
import { Label } from "@/components/ui/label";
import { useRenameProject } from "@/hooks/useProjectActions";
import type { ProjectRef } from "@/store/actions";
import { t } from "@/i18n/de";

export function RenameDialog({ project, onClose }: { project: ProjectRef; onClose: () => void }) {
  const [name, setName] = useState(project.name);
  const rename = useRenameProject();
  const trimmed = name.trim();
  const submit = () => {
    if (!trimmed || trimmed === project.name) return onClose();
    rename.mutate({ id: project.id, name: trimmed }, { onSuccess: onClose });
  };
  return (
    <Dialog open onOpenChange={(o) => !o && onClose()}>
      <DialogContent className="sm:max-w-md">
        <form
          className="grid gap-4"
          onSubmit={(e) => {
            e.preventDefault();
            submit();
          }}
        >
          <DialogHeader>
            <DialogTitle>{t.project.renameTitle}</DialogTitle>
            <DialogDescription>{t.project.renameHint}</DialogDescription>
          </DialogHeader>
          <div className="grid gap-2">
            <Label htmlFor="rename-project">{t.project.renameLabel}</Label>
            <Input
              id="rename-project"
              value={name}
              autoFocus
              maxLength={120}
              spellCheck={false}
              onFocus={(e) => e.currentTarget.select()}
              onChange={(e) => setName(e.target.value)}
            />
          </div>
          <DialogFooter>
            <Button type="button" variant="ghost" onClick={onClose}>
              {t.common.cancel}
            </Button>
            <Button type="submit" disabled={!trimmed || rename.isPending}>
              {t.project.renameSave}
            </Button>
          </DialogFooter>
        </form>
      </DialogContent>
    </Dialog>
  );
}
