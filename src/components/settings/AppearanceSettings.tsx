import { Monitor, Moon, Sun } from "lucide-react";
import type { Theme } from "@/api/types";
import { useSettings, useUpdateSettings } from "@/hooks/useSettings";
import { cn } from "@/lib/utils";
import { t } from "@/i18n/de";

const OPTIONS: { value: Theme; label: string; icon: typeof Sun }[] = [
  { value: "system", label: t.settings.themeSystem, icon: Monitor },
  { value: "light", label: t.settings.themeLight, icon: Sun },
  { value: "dark", label: t.settings.themeDark, icon: Moon },
];

export function AppearanceSettings() {
  const { data: settings } = useSettings();
  const update = useUpdateSettings();
  const current = settings?.theme ?? "system";

  return (
    <fieldset className="space-y-2">
      <legend className="mb-2 text-sm font-medium">{t.settings.appearance}</legend>
      <div className="grid grid-cols-3 gap-2" role="radiogroup">
        {OPTIONS.map(({ value, label, icon: Icon }) => (
          <button
            key={value}
            type="button"
            role="radio"
            aria-checked={current === value}
            onClick={() => update.mutate({ theme: value })}
            className={cn(
              "flex flex-col items-center gap-1.5 rounded-lg border p-3 text-xs transition-colors duration-150",
              current === value ? "border-primary bg-primary/5 text-foreground" : "hover:bg-muted",
            )}
          >
            <Icon className="size-5" />
            {label}
          </button>
        ))}
      </div>
    </fieldset>
  );
}
