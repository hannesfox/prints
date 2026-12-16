import { Label } from "@/components/ui/label";
import { Switch } from "@/components/ui/switch";
import { useSettings, useUpdateSettings } from "@/hooks/useSettings";
import { LANGUAGES, type Language, type LanguagePref, readLanguagePref, storeLanguagePref, t } from "@/i18n";
import { platformKey } from "@/lib/platform";

// Sprachnamen immer in der eigenen Sprache
const OPTIONS: { value: LanguagePref; label: string }[] = [
  { value: "system", label: t.settings.languageSystem },
  ...(Object.keys(LANGUAGES) as Language[]).map((value) => ({ value, label: LANGUAGES[value].name })),
];

/** Sprache (lädt die Oberfläche neu) und Hintergrundbetrieb. */
export function LanguageSettings() {
  const { data: settings } = useSettings();
  const update = useUpdateSettings();
  return (
    <div className="space-y-4 border-t pt-4">
      <div className="flex items-center justify-between gap-4">
        <div>
          <Label htmlFor="ui-language">{t.settings.language}</Label>
          <p className="text-xs text-muted-foreground">{t.settings.languageHint}</p>
        </div>
        <select
          id="ui-language"
          className="h-8 rounded-md border bg-background px-2 text-sm"
          defaultValue={readLanguagePref()}
          onChange={(e) => {
            storeLanguagePref(e.target.value as LanguagePref);
            window.location.reload();
          }}
        >
          {OPTIONS.map((l) => (
            <option key={l.value} value={l.value}>
              {l.label}
            </option>
          ))}
        </select>
      </div>
      <div className="flex items-start justify-between gap-4">
        <div>
          <Label htmlFor="close-to-tray">{t.settings.closeToTray}</Label>
          <p className="text-xs text-muted-foreground">
            {t.settings.closeToTrayHint(t.settings.trayPlace[platformKey])}
          </p>
        </div>
        <Switch
          id="close-to-tray"
          checked={settings?.closeToTray ?? true}
          onCheckedChange={(v) => update.mutate({ closeToTray: v })}
        />
      </div>
    </div>
  );
}
