import { useMemo, useState } from "react";
import { ChartColumn } from "lucide-react";
import type { StatRow } from "@/api/types";
import { useStatistics } from "@/hooks/useStatistics";
import { formatPrintTime, formatWeight } from "@/lib/format";
import { type Bucket, fillMonths, type Measure, sumBy } from "@/lib/stats";
import { cn } from "@/lib/utils";
import { numberLocale, t } from "@/i18n";
import { BarList } from "./BarList";
import { MonthChart } from "./MonthChart";

function Tile({ label, value, large }: { label: string; value: string; large?: boolean }) {
  return (
    <div className="rounded-xl border bg-card px-4 py-3">
      <dt className="truncate text-xs text-muted-foreground">{label}</dt>
      <dd className={cn("font-semibold tabular-nums", large ? "text-3xl" : "text-lg")}>{value}</dd>
    </div>
  );
}

const FORMAT: Record<Measure, (v: number) => string> = { time: formatPrintTime, weight: formatWeight };

const MEASURES: { id: Measure; label: string }[] = [
  { id: "time", label: t.meta.print_time_s },
  { id: "weight", label: t.meta.weight_g },
];

function Charts({ rows }: { rows: StatRow[] }) {
  const [measure, setMeasure] = useState<Measure>("time");
  const format = FORMAT[measure];
  const months = useMemo(() => fillMonths(sumBy(rows, (r) => r.month)), [rows]);
  const items = (buckets: Bucket[]) =>
    buckets.map((b) => ({ key: b.key, label: b.key || t.stats.unknown, value: b[measure], text: format(b[measure]) }));
  return (
    <>
      <div role="radiogroup" aria-label={t.stats.title} className="flex w-fit rounded-md bg-muted p-0.5 text-xs">
        {MEASURES.map((o) => (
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
        <BarList title={t.meta.filament_type} items={items(sumBy(rows, (r) => r.filament))} />
        <BarList title={t.meta.printer} items={items(sumBy(rows, (r) => r.printer))} />
      </div>
    </>
  );
}

/** Druckzeit und Gewicht der Bibliothek. */
export function StatisticsView() {
  const { data: stats } = useStatistics();
  const total = useMemo(() => sumBy(stats?.rows ?? [], () => "")[0], [stats]);
  if (!stats) return null;
  const count = (n: number) => n.toLocaleString(numberLocale);
  return (
    <div className="h-full overflow-y-auto">
      <div className="mx-auto max-w-4xl space-y-4 p-6">
        {total && (
          <dl className="grid grid-cols-2 gap-3">
            <Tile label={t.meta.print_time_s} value={formatPrintTime(total.time)} large />
            <Tile label={t.meta.weight_g} value={formatWeight(total.weight, stats.rows.some((r) => r.estimated))} large />
          </dl>
        )}
        <dl className="grid grid-cols-3 gap-3">
          <Tile label={t.settings.projects} value={count(stats.projects)} />
          <Tile label={t.detail.files} value={count(stats.files)} />
          <Tile label={t.storage.versions} value={count(stats.versions)} />
        </dl>
        {total ? (
          <>
            <Charts rows={stats.rows} />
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
