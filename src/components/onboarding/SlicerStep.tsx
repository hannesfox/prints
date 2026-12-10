import { Printer } from "lucide-react";
import { Button } from "@/components/ui/button";
import { useSettings, useUpdateSettings } from "@/hooks/useSettings";
import { useAddCustomSlicer, useSlicers } from "@/hooks/useSlicers";
import { t } from "@/i18n/de";
import { WizardFrame } from "./WizardFrame";

interface Props {
  step: number;
  total: number;
  onBack: () => void;
  onNext: () => void;
}

/** Erkannte Slicer zeigen, einen Standard für alle Dateitypen wählen. */
export function SlicerStep({ step, total, onBack, onNext }: Props) {
  const { data: slicers = [] } = useSlicers();
  const { data: settings } = useSettings();
  const update = useUpdateSettings();
  const add = useAddCustomSlicer();
  const current = settings?.defaultSlicers["3mf"] ?? slicers[0]?.id ?? "";

  return (
    <WizardFrame
      icon={<Printer className="size-6" />}
      title={t.slicer.wizardTitle}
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
      {slicers.length === 0 ? (
        <p>{t.slicer.none}</p>
      ) : (
        <>
          <p>{t.slicer.wizardText}</p>
          <div role="radiogroup" aria-label={t.slicer.wizardDefault} className="mt-3 space-y-1.5">
            {slicers.map((s) => (
              <label key={s.id} className="flex cursor-pointer items-center gap-2 rounded-md border px-3 py-2">
                <input
                  type="radio"
                  name="default-slicer"
                  className="accent-primary"
                  checked={current === s.id}
                  onChange={() => update.mutate({ defaultSlicers: { "3mf": s.id, stl: s.id, step: s.id } })}
                />
                <span className="font-medium text-foreground">{s.name}</span>
              </label>
            ))}
          </div>
        </>
      )}
      <div className="mt-3 flex items-center gap-3">
        <Button size="sm" variant="secondary" onClick={() => add.mutate()}>
          {t.slicer.add}
        </Button>
        <span className="text-xs">{t.slicer.later}</span>
      </div>
    </WizardFrame>
  );
}
