import { Files } from "lucide-react";
import { Button } from "@/components/ui/button";
import type { ImportPreview } from "@/api/types";
import { useStartImport } from "@/hooks/useImport";
import { useSettings } from "@/hooks/useSettings";
import { errorMessage } from "@/lib/errors";
import { useImportStore } from "@/store/import";
import { t } from "@/i18n/de";
import { ImportPanel } from "./ImportPanel";
import { WizardFrame } from "./WizardFrame";

interface Props {
  step: number;
  total: number;
  preview: ImportPreview;
  onBack: () => void;
  onNext: () => void;
}

export function FilesStep({ step, total, preview, onBack, onNext }: Props) {
  const { data: settings } = useSettings();
  const phase = useImportStore((s) => s.phase);
  const start = useStartImport();
  const needsImport = preview.fileCount > 0 && phase !== "finished";

  return (
    <WizardFrame
      icon={<Files className="size-6" />}
      title={t.onboarding.filesTitle}
      step={step}
      total={total}
      footer={
        <>
          <Button variant="ghost" onClick={onBack} disabled={phase === "running"}>
            {t.common.back}
          </Button>
          {needsImport ? (
            <Button
              disabled={phase === "running"}
              onClick={() =>
                start.mutate({ subfoldersAsProjects: settings?.importSubfoldersAsProjects ?? true })
              }
            >
              {phase === "running" ? t.importer.running : t.importer.start}
            </Button>
          ) : (
            <Button onClick={onNext}>{t.common.next}</Button>
          )}
        </>
      }
    >
      <ImportPanel preview={preview} />
      {start.isError && (
        <p role="alert" className="text-destructive">
          {errorMessage(start.error)}
        </p>
      )}
    </WizardFrame>
  );
}
