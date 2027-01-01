import { Archive, Loader2 } from "lucide-react";
import { Button } from "@/components/ui/button";
import { Progress } from "@/components/ui/progress";
import { useCreateBackup } from "@/hooks/useBackup";
import { pickFolder } from "@/hooks/usePickFolder";
import { useLibraryStatus, useSettings } from "@/hooks/useSettings";
import { formatVersionDate } from "@/lib/format";
import { useBackupStore } from "@/store/backup";
import { t } from "@/i18n";
import { AutoBackupSettings } from "./AutoBackupSettings";

/** Ganze Bibliothek als ZIP in einen frei wählbaren Ordner sichern. */
export function BackupSettings() {
  const { data: settings } = useSettings();
  const { data: status } = useLibraryStatus();
  const lastAt = status?.libraryId ? settings?.libraryBackups[status.libraryId]?.lastAt : null;
  const backup = useCreateBackup();
  const { running, percent } = useBackupStore();

  const start = async () => {
    const dir = await pickFolder(t.backup.dialogTitle, settings?.backupDir ?? undefined);
    if (dir) backup.mutate(dir);
  };

  return (
    <div className="space-y-2 border-t pt-4">
      <div className="flex items-center justify-between gap-4">
        <span className="text-sm font-medium">{t.backup.title}</span>
        <Button variant="outline" size="sm" disabled={running} onClick={() => void start()}>
          {running ? <Loader2 className="animate-spin" /> : <Archive />}
          {t.backup.create}
        </Button>
      </div>
      <p className="text-xs text-muted-foreground">{t.backup.text}</p>
      {running ? (
        <div className="space-y-1" aria-live="polite">
          <Progress value={percent} />
          <p className="text-xs text-muted-foreground">{t.backup.running(percent)}</p>
        </div>
      ) : (
        <p className="text-xs text-muted-foreground">
          {lastAt ? t.backup.last(formatVersionDate(lastAt)) : t.backup.never}
        </p>
      )}
      <AutoBackupSettings />
      <p className="text-xs text-muted-foreground">{t.backup.restoreHint}</p>
    </div>
  );
}
