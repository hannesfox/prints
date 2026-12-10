import { Button } from "@/components/ui/button";
import { useChangeLibraryFolder } from "@/hooks/useChangeLibraryFolder";
import { useLibraryStatus } from "@/hooks/useSettings";
import { errorMessage } from "@/lib/errors";
import { t } from "@/i18n/de";

function Row({ label, value }: { label: string; value: string }) {
  return (
    <div className="flex items-baseline justify-between gap-4 py-1">
      <dt className="shrink-0 text-muted-foreground">{label}</dt>
      <dd className="truncate text-right font-mono text-xs" data-selectable title={value}>
        {value}
      </dd>
    </div>
  );
}

export function LibraryFolderPicker() {
  const { data: status } = useLibraryStatus();
  const change = useChangeLibraryFolder();

  return (
    <div className="space-y-3">
      <dl className="text-sm">
        <Row label={t.settings.libraryFolder} value={status?.libraryPath ?? "–"} />
        <Row label={t.settings.libraryId} value={status?.libraryId ?? "–"} />
        <Row label={t.settings.projects} value={String(status?.projectCount ?? 0)} />
      </dl>
      <Button variant="outline" onClick={change.run} disabled={change.isPending}>
        {t.settings.changeFolder}
      </Button>
      {change.error != null && (
        <p role="alert" className="text-sm text-destructive">
          {errorMessage(change.error)}
        </p>
      )}
    </div>
  );
}
