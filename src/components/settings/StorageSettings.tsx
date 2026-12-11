import { useEffect, useState } from "react";
import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import { Label } from "@/components/ui/label";
import { ConfirmDialog } from "@/components/detail/ConfirmDialog";
import { useSettings, useUpdateSettings } from "@/hooks/useSettings";
import { useRunGc, useStorageStats, useVerifyLibrary } from "@/hooks/useStorage";
import { formatBytes } from "@/lib/format";
import { t } from "@/i18n/de";
import { VerifyReportView } from "./VerifyReportView";

function Stat({ label, value }: { label: string; value: string }) {
  return (
    <div className="flex items-baseline justify-between gap-4 py-0.5">
      <dt className="text-muted-foreground">{label}</dt>
      <dd className="tabular-nums">{value}</dd>
    </div>
  );
}

function MaxVersions() {
  const { data: settings } = useSettings();
  const update = useUpdateSettings();
  const [value, setValue] = useState("");
  useEffect(() => setValue(String(settings?.maxVersionsPerFile ?? 0)), [settings?.maxVersionsPerFile]);
  const save = () => {
    const n = Math.max(0, Math.min(10_000, Math.floor(Number(value) || 0)));
    setValue(String(n));
    if (n !== settings?.maxVersionsPerFile) update.mutate({ maxVersionsPerFile: n });
  };
  return (
    <div className="grid gap-1.5">
      <Label htmlFor="max-versions">{t.storage.maxVersions}</Label>
      <Input
        id="max-versions"
        type="number"
        min={0}
        className="w-28"
        value={value}
        onChange={(e) => setValue(e.target.value)}
        onBlur={save}
        onKeyDown={(e) => e.key === "Enter" && save()}
      />
      <p className="text-xs text-muted-foreground">{t.storage.maxVersionsHint}</p>
    </div>
  );
}

export function StorageSettings() {
  const { data: stats } = useStorageStats();
  const gc = useRunGc();
  const verify = useVerifyLibrary();
  const [confirmGc, setConfirmGc] = useState(false);

  return (
    <div className="space-y-4">
      <dl className="text-sm">
        <Stat label={t.storage.versions} value={String(stats?.versionCount ?? "–")} />
        <Stat label={t.storage.blobs} value={String(stats?.blobCount ?? "–")} />
        <Stat label={t.storage.size} value={stats ? formatBytes(stats.historyBytes) : "–"} />
      </dl>
      <MaxVersions />
      <div className="flex flex-wrap gap-2">
        <Button variant="outline" onClick={() => setConfirmGc(true)} disabled={gc.isPending}>
          {t.storage.gc}
        </Button>
        <Button variant="outline" onClick={() => verify.mutate()} disabled={verify.isPending}>
          {verify.isPending ? t.storage.verifying : t.storage.verify}
        </Button>
      </div>
      {verify.data && <VerifyReportView report={verify.data} />}
      <ConfirmDialog
        open={confirmGc}
        onOpenChange={setConfirmGc}
        title={t.storage.gcTitle}
        text={t.storage.gcText}
        confirmLabel={t.storage.gc}
        onConfirm={() => gc.mutate()}
      />
    </div>
  );
}
