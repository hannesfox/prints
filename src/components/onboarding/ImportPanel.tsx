import { Label } from "@/components/ui/label";
import { Progress } from "@/components/ui/progress";
import { Switch } from "@/components/ui/switch";
import type { ImportPreview } from "@/api/types";
import { useSettings, useUpdateSettings } from "@/hooks/useSettings";
import { progressPercent, useImportStore } from "@/store/import";
import { t } from "@/i18n/de";

/** Vorschau, Option, Fortschritt und Ergebnis eines Imports. Start-Button liefert der Aufrufer. */
export function ImportPanel({ preview }: { preview: ImportPreview }) {
  const { data: settings } = useSettings();
  const update = useUpdateSettings();
  const { phase, progress, report } = useImportStore();
  const subfolders = settings?.importSubfoldersAsProjects ?? true;

  return (
    <div className="space-y-4">
      <p className="truncate font-mono text-xs" data-selectable title={preview.libraryPath}>
        {preview.libraryPath}
      </p>
      <p className="text-2xl font-semibold text-foreground">
        {preview.fileCount > 0 ? t.onboarding.filesFound(preview.fileCount) : t.onboarding.filesNone}
      </p>
      {preview.existingLibrary && <p>{t.onboarding.filesExisting(preview.projectCount)}</p>}

      {phase === "idle" && preview.fileCount > 0 && (
        <>
          <p>{t.onboarding.filesExplain}</p>
          <div className="flex items-center justify-between rounded-lg bg-muted/60 px-3 py-2.5">
            <Label htmlFor="subfolders" className="text-foreground">
              {t.onboarding.subfoldersAsProjects}
            </Label>
            <Switch
              id="subfolders"
              checked={subfolders}
              onCheckedChange={(v) => update.mutate({ importSubfoldersAsProjects: v })}
            />
          </div>
        </>
      )}

      {phase === "running" && (
        <div className="space-y-2" aria-live="polite">
          <Progress value={progressPercent(progress)} aria-label={t.importer.running} />
          <div className="flex justify-between gap-3 text-xs">
            <span className="truncate" data-selectable>
              {progress?.current || t.importer.running}
            </span>
            {progress && <span className="shrink-0">{t.importer.progress(progress.done, progress.total)}</span>}
          </div>
        </div>
      )}

      {phase === "finished" && report && (
        <div className="space-y-2" aria-live="polite">
          <p className="font-medium text-foreground">{t.importer.doneTitle}</p>
          <p>{t.importer.summary(report.imported, report.updated, report.skipped)}</p>
          {report.errors.length > 0 && (
            <div className="rounded-lg bg-destructive/10 p-3 text-destructive">
              <p className="mb-1">{t.importer.errorsTitle(report.errors.length)}</p>
              <ul className="max-h-32 space-y-1 overflow-y-auto text-xs" data-selectable>
                {report.errors.map((e, i) => (
                  <li key={i}>
                    {e.path && <span className="font-mono">{e.path}: </span>}
                    {e.message}
                  </li>
                ))}
              </ul>
            </div>
          )}
        </div>
      )}
    </div>
  );
}
