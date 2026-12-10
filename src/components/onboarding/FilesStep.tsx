import { Files } from "lucide-react";
import { Button } from "@/components/ui/button";
import { Label } from "@/components/ui/label";
import { Switch } from "@/components/ui/switch";
import type { ImportPreview } from "@/api/types";
import { useSettings, useUpdateSettings } from "@/hooks/useSettings";
import { t } from "@/i18n/de";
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
  const update = useUpdateSettings();
  const subfolders = settings?.importSubfoldersAsProjects ?? true;

  return (
    <WizardFrame
      icon={<Files className="size-6" />}
      title={t.onboarding.filesTitle}
      step={step}
      total={total}
      footer={
        <>
          <Button variant="ghost" onClick={onBack}>
            {t.common.back}
          </Button>
          <Button onClick={onNext}>{t.common.next}</Button>
        </>
      }
    >
      <p className="truncate font-mono text-xs" data-selectable title={preview.libraryPath}>
        {preview.libraryPath}
      </p>
      <p className="text-2xl font-semibold text-foreground">
        {preview.fileCount > 0
          ? t.onboarding.filesFound(preview.fileCount)
          : t.onboarding.filesNone}
      </p>
      {preview.existingLibrary && <p>{t.onboarding.filesExisting(preview.projectCount)}</p>}
      {preview.fileCount > 0 && (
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
          <p className="text-xs">{t.onboarding.importLater}</p>
        </>
      )}
    </WizardFrame>
  );
}
