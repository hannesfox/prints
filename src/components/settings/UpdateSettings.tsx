import { useQuery } from "@tanstack/react-query";
import { Button } from "@/components/ui/button";
import { Progress } from "@/components/ui/progress";
import { appVersion } from "@/api/updater";
import { downloadPercent, useUpdaterStore } from "@/store/updater";
import { t } from "@/i18n/de";

function StatusLine() {
  const { phase, update, progress, error } = useUpdaterStore();
  const percent = downloadPercent(progress);
  switch (phase) {
    case "checking":
      return <p className="text-sm text-muted-foreground">{t.updater.checking}</p>;
    case "upToDate":
      return <p className="text-sm text-muted-foreground">{t.updater.upToDate}</p>;
    case "available":
      return <p className="text-sm font-medium">{t.updater.available(update?.version ?? "")}</p>;
    case "downloading":
      return (
        <div className="space-y-1.5">
          <p className="text-sm">{percent === null ? t.updater.downloading : t.updater.downloadingPercent(percent)}</p>
          <Progress value={percent ?? 0} aria-label={t.updater.downloading} />
        </div>
      );
    case "restarting":
      return <p className="text-sm">{t.updater.restarting}</p>;
    case "error":
      return <p className="text-sm text-destructive">{t.updater.error(error ?? "")}</p>;
    default:
      return null;
  }
}

/** Installierte Version, Update-Suche und -Installation. */
export function UpdateSettings() {
  const { phase, update, check, install } = useUpdaterStore();
  const { data: version } = useQuery({ queryKey: ["appVersion"], queryFn: appVersion, staleTime: Infinity });
  const busy = phase === "checking" || phase === "downloading" || phase === "restarting";
  const canInstall = !!update && (phase === "available" || phase === "error");

  return (
    <div className="space-y-2 border-t pt-4">
      <div className="flex items-center justify-between gap-4">
        <div>
          <p className="text-sm font-medium">{t.updater.title}</p>
          {version && <p className="text-xs text-muted-foreground">{t.updater.currentVersion(version)}</p>}
        </div>
        {canInstall ? (
          <Button size="sm" onClick={() => void install()}>
            {phase === "error" ? t.updater.retry : t.updater.install}
          </Button>
        ) : (
          <Button variant="outline" size="sm" disabled={busy} onClick={() => void check()}>
            {t.updater.check}
          </Button>
        )}
      </div>
      <StatusLine />
      {update?.body && (phase === "available" || phase === "error") && (
        <details className="text-sm">
          <summary className="cursor-pointer text-muted-foreground">{t.updater.notes}</summary>
          <p className="mt-1 whitespace-pre-wrap text-xs text-muted-foreground">{update.body}</p>
        </details>
      )}
    </div>
  );
}
