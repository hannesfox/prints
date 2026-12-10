import { useState } from "react";
import { Boxes, PartyPopper } from "lucide-react";
import { Button } from "@/components/ui/button";
import type { ImportPreview } from "@/api/types";
import { useUpdateSettings } from "@/hooks/useSettings";
import { useImportStore } from "@/store/import";
import { t } from "@/i18n/de";
import { FilesStep } from "./FilesStep";
import { FolderStep } from "./FolderStep";
import { SlicerStep } from "./SlicerStep";
import { WizardFrame } from "./WizardFrame";

type Step = "welcome" | "folder" | "files" | "slicer" | "done";
const STEPS: Step[] = ["welcome", "folder", "files", "slicer", "done"];

/** Ersteinrichtung: Willkommen → Ordner → Dateien → Slicer → Fertig. */
export function FirstRunWizard() {
  const [step, setStep] = useState<Step>("welcome");
  const [preview, setPreview] = useState<ImportPreview | null>(null);
  const update = useUpdateSettings();
  const index = STEPS.indexOf(step);
  const total = STEPS.length;

  if (step === "folder") {
    return (
      <FolderStep
        step={index}
        total={total}
        onBack={() => setStep("welcome")}
        onChosen={(p) => {
          useImportStore.getState().reset();
          setPreview(p);
          setStep("files");
        }}
      />
    );
  }

  if (step === "files" && preview) {
    return (
      <FilesStep
        step={index}
        total={total}
        preview={preview}
        onBack={() => setStep("folder")}
        onNext={() => setStep("slicer")}
      />
    );
  }

  if (step === "slicer") {
    return <SlicerStep step={index} total={total} onBack={() => setStep("files")} onNext={() => setStep("done")} />;
  }

  if (step === "done") {
    return (
      <WizardFrame
        icon={<PartyPopper className="size-6" />}
        title={t.onboarding.doneTitle}
        step={index}
        total={total}
        footer={
          <Button
            disabled={update.isPending}
            onClick={() => update.mutate({ onboardingCompleted: true })}
          >
            {t.onboarding.finish}
          </Button>
        }
      >
        <p>{t.onboarding.doneText}</p>
      </WizardFrame>
    );
  }

  return (
    <WizardFrame
      icon={<Boxes className="size-6" />}
      title={t.onboarding.welcomeTitle}
      step={index}
      total={total}
      footer={<Button onClick={() => setStep("folder")}>{t.onboarding.start}</Button>}
    >
      <p>{t.onboarding.welcomeText}</p>
    </WizardFrame>
  );
}
