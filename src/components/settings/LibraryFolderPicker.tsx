import { Button } from "@/components/ui/button";
import { useChangeLibraryFolder } from "@/hooks/useChangeLibraryFolder";
import { useRescanLibrary } from "@/hooks/useImport";
import { useLibraryStatus } from "@/hooks/useSettings";
import { errorMessage } from "@/lib/errors";
import { useImportStore } from "@/store/import";
import { t } from "@/i18n";
import { LibraryList } from "./LibraryList";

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
  const rescan = useRescanLibrary();
  const importing = useImportStore((s) => s.phase === "running");

  return (
    <div className="space-y-3">
      <LibraryList />
      <dl className="text-sm">
        <Row label={t.settings.libraryFolder} value={status?.libraryPath ?? "–"} />
        <Row label={t.settings.libraryId} value={status?.libraryId ?? "–"} />
        <Row label={t.settings.projects} value={String(status?.projectCount ?? 0)} />
      </dl>
      <div className="flex flex-wrap gap-2">
        <Button variant="outline" onClick={change.run} disabled={change.isPending || importing}>
          {t.libraries.add}
        </Button>
        <Button variant="outline" onClick={() => rescan.mutate()} disabled={importing}>
          {importing ? t.importer.running : t.importer.rescan}
        </Button>
      </div>
      {[rescan.error].map(
        (err, i) =>
          err != null && (
            <p key={i} role="alert" className="text-sm text-destructive">
              {errorMessage(err)}
            </p>
          ),
      )}
    </div>
  );
}
