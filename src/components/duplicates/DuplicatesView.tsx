import { Box, ChevronRight, Copy, Loader2 } from "lucide-react";
import type { DuplicateFile, DuplicateGroup } from "@/api/types";
import { useDuplicates, useVersionThumbnail } from "@/hooks/useDuplicates";
import { formatBytes } from "@/lib/format";
import { tileDate } from "@/lib/grouping";
import { useDetailStore } from "@/store/detail";
import { t } from "@/i18n";

function Thumb({ versionId }: { versionId: string }) {
  const { data: url } = useVersionThumbnail(versionId);
  return (
    <div className="flex size-12 shrink-0 items-center justify-center overflow-hidden rounded-md bg-muted">
      {url ? (
        <img src={url} alt="" draggable={false} className="size-full object-contain" />
      ) : (
        <Box className="size-5 text-muted-foreground" aria-hidden />
      )}
    </div>
  );
}

function FileRow({ file }: { file: DuplicateFile }) {
  const open = useDetailStore((s) => s.open);
  return (
    <li>
      <button
        type="button"
        onClick={() => open(file.projectId)}
        aria-label={t.duplicates.open(file.projectName)}
        className="flex w-full items-center gap-3 rounded-md px-2 py-1.5 text-left transition-colors duration-150 hover:bg-muted"
      >
        <Thumb versionId={file.versionId} />
        <span className="min-w-0 flex-1">
          <span className="block truncate text-sm font-medium">{file.projectName}</span>
          <span className="block truncate text-xs text-muted-foreground">
            {file.fileName} · {tileDate(file.updatedAt)}
          </span>
        </span>
        <ChevronRight className="size-4 text-muted-foreground" aria-hidden />
      </button>
    </li>
  );
}

function Group({ group }: { group: DuplicateGroup }) {
  return (
    <section className="rounded-xl border bg-card p-3">
      <h3 className="mb-1 flex items-center gap-2 px-2 text-xs font-medium text-muted-foreground">
        <Copy className="size-3.5" aria-hidden />
        {t.duplicates.group(group.files.length, formatBytes(group.size))}
      </h3>
      <ul className="space-y-0.5">
        {group.files.map((f) => (
          <FileRow key={f.fileId} file={f} />
        ))}
      </ul>
    </section>
  );
}

/** Dateien mit identischem Inhalt, gruppiert; Klick öffnet das Projekt. */
export function DuplicatesView() {
  const { data: groups, isLoading } = useDuplicates(true);

  if (isLoading || !groups) {
    return (
      <div className="flex h-full items-center justify-center gap-2 text-sm text-muted-foreground">
        <Loader2 className="size-4 animate-spin" aria-hidden />
        {t.duplicates.loading}
      </div>
    );
  }
  if (groups.length === 0) {
    return (
      <div className="flex h-full flex-col items-center justify-center gap-2 p-8 text-center">
        <Copy className="size-10 text-muted-foreground/60" aria-hidden />
        <p className="font-medium">{t.duplicates.none}</p>
        <p className="max-w-sm text-sm text-muted-foreground">{t.duplicates.noneHint}</p>
      </div>
    );
  }
  const wasted = groups.reduce((sum, g) => sum + g.redundantBytes, 0);
  return (
    <div className="h-full overflow-y-auto">
      <div className="mx-auto max-w-3xl space-y-3 p-6">
        <p className="text-sm font-medium">{t.duplicates.summary(groups.length, formatBytes(wasted))}</p>
        <p className="text-xs text-muted-foreground">{t.duplicates.hint}</p>
        {groups.map((g) => (
          <Group key={g.hash} group={g} />
        ))}
      </div>
    </div>
  );
}
