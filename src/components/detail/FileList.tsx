import { useState } from "react";
import { TriangleAlert } from "lucide-react";
import type { FileInfo } from "@/api/types";
import { Button } from "@/components/ui/button";
import { useRestoreVersion } from "@/hooks/useDetail";
import { cn } from "@/lib/utils";
import { t } from "@/i18n/de";
import { ConfirmDialog } from "./ConfirmDialog";
import { useForgetFile } from "@/hooks/useDetail";

interface Props {
  files: FileInfo[];
  selectedId: string | null;
  onSelect: (id: string) => void;
}

function MissingActions({ file }: { file: FileInfo }) {
  const restore = useRestoreVersion();
  const forget = useForgetFile();
  const [confirm, setConfirm] = useState(false);
  return (
    <div className="mt-1.5 ml-1 space-y-1.5 rounded-md bg-amber-500/10 p-2 text-xs">
      <p className="text-muted-foreground">{t.detail.missingHint}</p>
      <div className="flex flex-wrap gap-1.5">
        <Button
          size="xs"
          variant="secondary"
          disabled={!file.headVersionId || restore.isPending}
          onClick={() => file.headVersionId && restore.mutate(file.headVersionId)}
        >
          {t.detail.restoreLatest}
        </Button>
        <Button size="xs" variant="ghost" onClick={() => setConfirm(true)}>
          {t.detail.forget}
        </Button>
      </div>
      <ConfirmDialog
        open={confirm}
        onOpenChange={setConfirm}
        title={t.detail.forgetTitle}
        text={t.detail.forgetText(file.fileName)}
        confirmLabel={t.detail.forget}
        destructive
        onConfirm={() => forget.mutate(file.id)}
      />
    </div>
  );
}

export function FileList({ files, selectedId, onSelect }: Props) {
  if (files.length === 0) return <p className="text-sm text-muted-foreground">{t.detail.noFiles}</p>;
  return (
    <ul className="space-y-0.5">
      {files.map((f) => (
        <li key={f.id}>
          <button
            type="button"
            onClick={() => onSelect(f.id)}
            aria-current={f.id === selectedId ? "true" : undefined}
            className={cn(
              "flex w-full items-center gap-2 rounded-md px-2 py-1.5 text-left text-sm transition-colors duration-150",
              f.id === selectedId ? "bg-accent font-medium" : "hover:bg-accent/60",
            )}
          >
            <span className="min-w-0 flex-1 truncate" title={f.fileName}>
              {f.fileName}
            </span>
            {f.missing && (
              <span className="flex items-center gap-1 text-xs text-amber-600 dark:text-amber-400">
                <TriangleAlert className="size-3.5" />
                {t.detail.missing}
              </span>
            )}
            <span className="text-xs text-muted-foreground tabular-nums">{t.library.versionBadge(f.headNumber)}</span>
          </button>
          {f.missing && f.id === selectedId && <MissingActions file={f} />}
        </li>
      ))}
    </ul>
  );
}
