import { Button } from "@/components/ui/button";
import { Label } from "@/components/ui/label";
import { useSettings, useUpdateSettings } from "@/hooks/useSettings";
import { useIgnoredFolders, useUnignoreFolder } from "@/hooks/useStorage";
import { t } from "@/i18n/de";

const INTERVALS = [0, 5, 15, 30, 60];

/** Periodisches Einlesen + ignorierte Ordner. */
export function LibraryMaintenance() {
  const { data: settings } = useSettings();
  const update = useUpdateSettings();
  const { data: ignored = [] } = useIgnoredFolders();
  const unignore = useUnignoreFolder();
  return (
    <div className="space-y-4 border-t pt-4">
      <div className="flex items-center justify-between gap-4">
        <Label htmlFor="rescan-interval">{t.storage.rescanInterval}</Label>
        <select
          id="rescan-interval"
          className="h-8 rounded-md border bg-background px-2 text-sm"
          value={settings?.rescanIntervalMinutes ?? 5}
          onChange={(e) => update.mutate({ rescanIntervalMinutes: Number(e.target.value) })}
        >
          {INTERVALS.map((n) => (
            <option key={n} value={n}>
              {n === 0 ? t.storage.rescanOff : t.storage.minutes(n)}
            </option>
          ))}
        </select>
      </div>
      <div className="space-y-1.5">
        <p className="text-sm font-medium">{t.storage.ignored}</p>
        {ignored.length === 0 ? (
          <p className="text-sm text-muted-foreground">{t.storage.ignoredNone}</p>
        ) : (
          <ul className="space-y-1">
            {ignored.map((f) => (
              <li key={f.folderName} className="flex items-center justify-between gap-2 text-sm">
                <span className="truncate font-mono text-xs" title={f.folderName}>
                  {f.folderName}
                </span>
                <Button size="sm" variant="outline" disabled={unignore.isPending} onClick={() => unignore.mutate(f.folderName)}>
                  {t.storage.unignore}
                </Button>
              </li>
            ))}
          </ul>
        )}
      </div>
    </div>
  );
}
