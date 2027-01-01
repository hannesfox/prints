import { toast } from "sonner";
import type { BackupMode, SettingsPatch } from "@/api/types";
import { Button } from "@/components/ui/button";
import { Label } from "@/components/ui/label";
import { pickFolder } from "@/hooks/usePickFolder";
import { useSettings, useUpdateSettings } from "@/hooks/useSettings";
import { errorMessage } from "@/lib/errors";
import { t } from "@/i18n";

const INTERVALS = [
  { days: 1, label: t.autoBackup.daily },
  { days: 7, label: t.autoBackup.weekly },
  { days: 30, label: t.autoBackup.monthly },
];
const KEEP = [1, 3, 5, 10, 20];
const selectClass = "h-8 rounded-md border bg-background px-2 text-sm";

/** Sicherungen von Hand oder automatisch nach Zeitplan. */
export function AutoBackupSettings() {
  const { data: settings } = useSettings();
  const update = useUpdateSettings();
  if (!settings) return null;
  const save = (patch: SettingsPatch) => update.mutate(patch, { onError: (e) => toast.error(errorMessage(e)) });
  const chooseFolder = () => pickFolder(t.backup.dialogTitle, settings.backupDir ?? undefined);

  const setMode = async (backupMode: BackupMode) => {
    if (backupMode === "manual" || settings.backupDir) return save({ backupMode });
    // Automatik braucht einen Zielordner; ohne Auswahl bleibt es beim alten Stand.
    const backupDir = await chooseFolder();
    if (backupDir) save({ backupMode, backupDir });
  };

  return (
    <div className="space-y-3">
      <div className="flex items-center justify-between gap-4">
        <Label htmlFor="backup-mode">{t.autoBackup.mode}</Label>
        <select
          id="backup-mode"
          className={selectClass}
          value={settings.backupMode}
          onChange={(e) => void setMode(e.target.value as BackupMode)}
        >
          <option value="manual">{t.autoBackup.manual}</option>
          <option value="auto">{t.autoBackup.auto}</option>
        </select>
      </div>
      {settings.backupMode === "auto" && (
        <>
          <div className="flex items-center justify-between gap-4 text-sm">
            <span className="shrink-0 font-medium">{t.autoBackup.folder}</span>
            <span className="min-w-0 flex-1 truncate text-right font-mono text-xs" title={settings.backupDir ?? undefined}>
              {settings.backupDir ?? "–"}
            </span>
            <Button
              size="sm"
              variant="outline"
              onClick={() => void chooseFolder().then((backupDir) => backupDir && save({ backupDir }))}
            >
              {t.common.choose}
            </Button>
          </div>
          <div className="flex items-center justify-between gap-4">
            <Label htmlFor="backup-interval">{t.autoBackup.interval}</Label>
            <select
              id="backup-interval"
              className={selectClass}
              value={settings.backupIntervalDays}
              onChange={(e) => save({ backupIntervalDays: Number(e.target.value) })}
            >
              {INTERVALS.map((i) => (
                <option key={i.days} value={i.days}>
                  {i.label}
                </option>
              ))}
            </select>
          </div>
          <div className="flex items-center justify-between gap-4">
            <Label htmlFor="backup-keep">{t.autoBackup.keep}</Label>
            <select
              id="backup-keep"
              className={selectClass}
              value={settings.backupKeep}
              onChange={(e) => save({ backupKeep: Number(e.target.value) })}
            >
              {KEEP.map((n) => (
                <option key={n} value={n}>
                  {n}
                </option>
              ))}
            </select>
          </div>
          <p className="text-xs text-muted-foreground">{t.autoBackup.hint}</p>
        </>
      )}
    </div>
  );
}
