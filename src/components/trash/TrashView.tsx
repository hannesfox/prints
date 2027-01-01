import { useState } from "react";
import { Box, RotateCcw, Trash2 } from "lucide-react";
import { thumbnailUrl } from "@/api/commands";
import type { TrashedProject } from "@/api/types";
import { ConfirmDialog } from "@/components/detail/ConfirmDialog";
import { Button } from "@/components/ui/button";
import { usePurge, useRestoreProject, useTrash } from "@/hooks/useTrash";
import { tileDate } from "@/lib/grouping";
import { t } from "@/i18n";

function Row({ project, onPurge }: { project: TrashedProject; onPurge: () => void }) {
  const restore = useRestoreProject();
  return (
    <li className="flex items-center gap-3 px-3 py-2">
      <div className="flex size-12 shrink-0 items-center justify-center overflow-hidden rounded-md bg-muted">
        {project.thumbnailPath ? (
          <img src={thumbnailUrl(project.thumbnailPath)} alt="" draggable={false} className="size-full object-contain" />
        ) : (
          <Box className="size-5 text-muted-foreground" aria-hidden />
        )}
      </div>
      <div className="min-w-0 flex-1">
        <p className="truncate text-sm font-medium">{project.name}</p>
        <p className="truncate text-xs text-muted-foreground">
          {t.trash.deletedAt(tileDate(project.deletedAt))} · {t.trash.purgeAt(tileDate(project.purgeAt))}
        </p>
        <p className="truncate text-xs text-muted-foreground">
          {t.library.versionCount(project.versionCount)}
          {project.folderKept && ` · ${t.trash.folderKept}`}
        </p>
      </div>
      <Button size="sm" variant="secondary" disabled={restore.isPending} onClick={() => restore.mutate(project)}>
        <RotateCcw />
        {t.versions.restore}
      </Button>
      <Button size="icon-sm" variant="ghost" aria-label={`${t.trash.purge}: ${project.name}`} title={t.trash.purge} onClick={onPurge}>
        <Trash2 />
      </Button>
    </li>
  );
}

/** „Zuletzt gelöscht“: 30 Tage lang samt Verlauf wiederherstellbar. */
export function TrashView() {
  const { data: projects } = useTrash();
  const purge = usePurge();
  const [confirm, setConfirm] = useState<TrashedProject | "all" | null>(null);
  if (!projects) return null;
  if (projects.length === 0) {
    return (
      <div className="flex h-full flex-col items-center justify-center gap-2 p-8 text-center">
        <Trash2 className="size-10 text-muted-foreground/60" aria-hidden />
        <p className="font-medium">{t.trash.none}</p>
        <p className="max-w-sm text-sm text-muted-foreground">{t.trash.hint}</p>
      </div>
    );
  }
  return (
    <div className="h-full overflow-y-auto">
      <div className="mx-auto max-w-3xl space-y-3 p-6">
        <div className="flex items-center justify-between gap-4">
          <p className="text-xs text-muted-foreground">{t.trash.hint}</p>
          <Button size="sm" variant="outline" disabled={purge.isPending} onClick={() => setConfirm("all")}>
            {t.trash.emptyAll}
          </Button>
        </div>
        <ul className="divide-y rounded-xl border bg-card">
          {projects.map((p) => (
            <Row key={p.id} project={p} onPurge={() => setConfirm(p)} />
          ))}
        </ul>
      </div>
      <ConfirmDialog
        open={confirm !== null}
        onOpenChange={(o) => !o && setConfirm(null)}
        title={confirm === "all" || !confirm ? t.trash.emptyTitle : t.trash.purgeTitle(confirm.name)}
        text={t.trash.purgeText}
        confirmLabel={t.trash.purge}
        destructive
        onConfirm={() => confirm && purge.mutate(confirm === "all" ? null : confirm.id)}
      />
    </div>
  );
}
