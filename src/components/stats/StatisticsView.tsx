import { useMemo, useState } from "react";
import { ChartColumn } from "lucide-react";
import type { Settings, StatRow } from "@/api/types";
import { useSettings } from "@/hooks/useSettings";
import { useStatistics } from "@/hooks/useStatistics";
import { formatMoney } from "@/lib/cost";
import { formatPrintTime } from "@/lib/format";
import { type Bucket, fillMonths, type Measure, sumBy } from "@/lib/stats";
import { cn } from "@/lib/utils";
import { numberLocale, t } from "@/i18n";
import { BarList } from "./BarList";
import { MonthChart } from "./MonthChart";

function Tile({ label, value }: { label: string; value: string }) {
  return (
    <div className="rounded-xl border bg-card px-4 py-3">
      <dt className="truncate text-xs text-muted-foreground">{label}</dt>
      <dd className="text-xl font-semibold tabular-nums">{value}</dd>
    </div>
  );
}

const grams = (g: number) =>
  g >= 1000
    ? `${(g / 1000).toLocaleString(numberLocale, { maximumFractionDigits: 2 })} kg`
    : `${Math.round(g).toLocaleString(numberLocale)} g`;

function formatter(measure: Measure, settings: Settings | undefined) {
  if (measure === "weight") return grams;
  if (measure === "time") return formatPrintTime;
  return (v: number) => formatMoney(v, settings?.currency ?? "EUR");
}

function Charts({ rows, settings, hasCost }: { rows: StatRow[]; settings?: Settings; hasCost: boolean }) {
  const [chosen, setMeasure] = useState<Measure>("weight");
  const measure = chosen === "cost" && !hasCost ? "weight" : chosen;
  const format = formatter(measure, settings);
  const months = useMemo(() => fillMonths(sumBy(rows, (r) => r.month, settings)), [rows, settings]);
  const options: { id: Measure; label: string }[] = [
    { id: "weight", label: t.meta.weight_g },
    { id: "time", label: t.meta.print_time_s },
    ...(hasCost ? [{ id: "cost" as const, label: t.costs.title }] : []),
  ];
  const items = (buckets: Bucket[]) =>
    buckets.map((b) => ({ key: b.key, label: b.key || t.stats.unknown, value: b[measure], text: format(b[measure]) }));
  return (
    <>
      <div role="radiogroup" aria-label={t.stats.title} className="flex w-fit rounded-md bg-muted p-0.5 text-xs">
        {options.map((o) => (
          <button
            key={o.id}
            type="button"
            role="radio"
            aria-checked={measure === o.id}
            onClick={() => setMeasure(o.id)}
            className={cn(
              "rounded px-2.5 py-1 transition-colors duration-150",
              measure === o.id ? "bg-background font-medium shadow-sm" : "text-muted-foreground hover:text-foreground",
            )}
          >
            {o.label}
          </button>
        ))}
      </div>
      <MonthChart months={months} measure={measure} format={format} />
      <div className="grid items-start gap-3 md:grid-cols-2">
        <BarList title={t.meta.filament_type} items={items(sumBy(rows, (r) => r.filament, settings))} />
        <BarList title={t.meta.printer} items={items(sumBy(rows, (r) => r.printer, settings))} />
      </div>
    </>
  );
}

/** Filament, Druckzeit und Kosten der Bibliothek. */
export function StatisticsView() {
  const { data: stats } = useStatistics();
  const { data: settings } = useSettings();
  const total = useMemo(() => sumBy(stats?.rows ?? [], () => "", settings)[0], [stats, settings]);
  if (!stats) return null;
  const hasCost = !!total && total.cost > 0;
  const count = (n: number) => n.toLocaleString(numberLocale);
  return (
    <div className="h-full overflow-y-auto">
      <div className="mx-auto max-w-4xl space-y-4 p-6">
        <dl className="grid grid-cols-2 gap-3 md:grid-cols-3">
          <Tile label={t.settings.projects} value={count(stats.projects)} />
          <Tile label={t.detail.files} value={count(stats.files)} />
          <Tile label={t.storage.versions} value={count(stats.versions)} />
          {total && <Tile label={t.meta.weight_g} value={grams(total.weight)} />}
          {total && <Tile label={t.meta.print_time_s} value={formatPrintTime(total.time)} />}
          {hasCost && <Tile label={t.costs.title} value={formatMoney(total.cost, settings?.currency ?? "EUR")} />}
        </dl>
        {total ? (
          <>
            <Charts rows={stats.rows} settings={settings} hasCost={hasCost} />
            {!hasCost && <p className="text-sm text-muted-foreground">{t.stats.noPrice}</p>}
            <p className="text-xs text-muted-foreground">{t.stats.hint}</p>
          </>
        ) : (
          <div className="flex flex-col items-center gap-2 py-16 text-center text-sm text-muted-foreground">
            <ChartColumn className="size-10 opacity-60" aria-hidden />
            {t.stats.none}
          </div>
        )}
      </div>
    </div>
  );
}
