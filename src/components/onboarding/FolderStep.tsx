import { useEffect, useState } from "react";
import { documentDir, join } from "@tauri-apps/api/path";
import { FolderOpen, Sparkles } from "lucide-react";
import { Button } from "@/components/ui/button";
import type { ImportPreview } from "@/api/types";
import { useSetLibraryPath } from "@/hooks/useSettings";
import { pickFolder } from "@/hooks/usePickFolder";
import { errorMessage } from "@/lib/errors";
import { t } from "@/i18n/de";
import { WizardFrame } from "./WizardFrame";

interface Props {
  step: number;
  total: number;
  onBack: () => void;
  onChosen: (preview: ImportPreview) => void;
}

export function FolderStep({ step, total, onBack, onChosen }: Props) {
  const [suggestion, setSuggestion] = useState<string | null>(null);
  const setPath = useSetLibraryPath();

  useEffect(() => {
    documentDir()
      .then((docs) => join(docs, "3D-Druck"))
      .then(setSuggestion)
      .catch(() => setSuggestion(null));
  }, []);

  const choose = (path: string, createIfMissing: boolean) =>
    setPath.mutate({ path, createIfMissing }, { onSuccess: onChosen });

  const browse = async () => {
    const path = await pickFolder(t.onboarding.folderDialogTitle, suggestion ?? undefined);
    if (path) choose(path, false);
  };

  return (
    <WizardFrame
      icon={<FolderOpen className="size-6" />}
      title={t.onboarding.folderTitle}
      step={step}
      total={total}
      footer={
        <Button variant="ghost" onClick={onBack}>
          {t.common.back}
        </Button>
      }
    >
      <p>{t.onboarding.folderText}</p>
      <div className="flex flex-col gap-2">
        {suggestion && (
          <Button
            size="lg"
            className="h-auto justify-start py-2.5 text-left"
            disabled={setPath.isPending}
            onClick={() => choose(suggestion, true)}
          >
            <Sparkles />
            <span className="flex min-w-0 flex-col">
              <span>{t.onboarding.folderSuggestion}</span>
              <span className="truncate text-xs opacity-80" data-selectable>
                {suggestion}
              </span>
            </span>
          </Button>
        )}
        <Button variant="outline" size="lg" disabled={setPath.isPending} onClick={browse}>
          {t.onboarding.folderChoose}
        </Button>
      </div>
      {setPath.isError && (
        <p role="alert" className="text-destructive">
          {errorMessage(setPath.error)}
        </p>
      )}
    </WizardFrame>
  );
}
