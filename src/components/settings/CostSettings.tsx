import { useState } from "react";
import { Input } from "@/components/ui/input";
import { Label } from "@/components/ui/label";
import { useFacets } from "@/hooks/useAnnotations";
import { useSettings, useUpdateSettings } from "@/hooks/useSettings";
import { t } from "@/i18n";

const CURRENCIES = ["EUR", "CHF", "USD", "GBP", "PLN", "CZK", "HUF", "BAM", "UAH", "BRL", "JPY", "CNY"];

/** Zahlenfeld, das erst beim Verlassen oder mit Enter speichert. */
function PriceInput({ id, label, value, onSave }: { id: string; label: string; value: number; onSave: (v: number) => void }) {
  const [draft, setDraft] = useState<string | null>(null);
  const commit = () => {
    const n = draft === null ? value : Number(draft.replace(",", ".") || 0);
    if (Number.isFinite(n) && n >= 0 && n <= 10_000 && n !== value) onSave(n);
    setDraft(null);
  };
  return (
    <div className="flex items-center justify-between gap-4">
      <Label htmlFor={id} className="min-w-0 truncate font-normal">
        {label}
      </Label>
      <Input
        id={id}
        inputMode="decimal"
        className="h-8 w-24 text-right tabular-nums"
        value={draft ?? (value > 0 ? String(value) : "")}
        placeholder="0"
        onChange={(e) => setDraft(e.target.value)}
        onBlur={commit}
        onKeyDown={(e) => e.key === "Enter" && commit()}
      />
    </div>
  );
}

/** Filamentpreise für die Materialkosten. */
export function CostSettings() {
  const { data: settings } = useSettings();
  const { data: facets } = useFacets();
  const update = useUpdateSettings();
  if (!settings) return null;
  const prices = settings.filamentPrices;
  const single = (facets?.filaments ?? []).flatMap((f) => f.value.split(", "));
  const materials = [...new Set([...Object.keys(prices), ...single])].filter(Boolean).sort();
  const savePrice = (material: string, value: number) => {
    const next = { ...prices };
    if (value > 0) next[material] = value;
    else delete next[material];
    update.mutate({ filamentPrices: next });
  };
  return (
    <div className="space-y-2 border-t pt-4">
      <p className="text-sm font-medium">{t.costs.title}</p>
      <div className="flex items-center justify-between gap-4">
        <Label htmlFor="currency" className="font-normal">
          {t.costs.currency}
        </Label>
        <select
          id="currency"
          className="h-8 w-24 rounded-md border bg-background px-2 text-sm"
          value={settings.currency}
          onChange={(e) => update.mutate({ currency: e.target.value })}
        >
          {[...new Set([settings.currency, ...CURRENCIES])].map((c) => (
            <option key={c} value={c}>
              {c}
            </option>
          ))}
        </select>
      </div>
      <PriceInput
        id="price-default"
        label={t.costs.pricePerKg}
        value={settings.filamentPricePerKg}
        onSave={(v) => update.mutate({ filamentPricePerKg: v })}
      />
      {materials.length > 0 && (
        <details>
          <summary className="cursor-pointer text-sm text-muted-foreground">{t.costs.perMaterial}</summary>
          <div className="mt-2 space-y-1.5 pl-4">
            {materials.map((m) => (
              <PriceInput key={m} id={`price-${m}`} label={m} value={prices[m] ?? 0} onSave={(v) => savePrice(m, v)} />
            ))}
          </div>
        </details>
      )}
      <p className="text-xs text-muted-foreground">{t.costs.hint}</p>
    </div>
  );
}
