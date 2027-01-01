import { Tooltip, TooltipContent, TooltipTrigger } from "@/components/ui/tooltip";
import { monthLabel } from "@/lib/grouping";
import type { Bucket, Measure } from "@/lib/stats";
import { numberLocale, t } from "@/i18n";

interface Props {
  months: Bucket[];
  measure: Measure;
  format: (v: number) => string;
}

/** Mitte des Monats: unabhängig von der Zeitzone derselbe Monat. */
const monthIso = (key: string) => `${key}-15T12:00:00Z`;

/** Säulen je Monat. Die genauen Werte stehen im Tooltip und in der Tabelle für Screenreader. */
export function MonthChart({ months, measure, format }: Props) {
  const max = Math.max(...months.map((m) => m[measure]), 0);
  return (
    <section className="rounded-xl border bg-card p-4">
      <div className="mb-3 flex items-baseline justify-between gap-3">
        <h3 className="text-sm font-medium">{t.stats.perMonth}</h3>
        <span className="text-xs text-muted-foreground tabular-nums">max. {format(max)}</span>
      </div>
      <div className="overflow-x-auto" aria-hidden>
        <div className="flex min-w-full">
          {months.map((m, i) => (
            <Tooltip key={m.key}>
              <TooltipTrigger asChild>
                <div className="group flex min-w-8 flex-1 flex-col items-center">
                  <div className="flex h-40 w-full items-end justify-center border-b">
                    <div
                      className="w-full max-w-6 rounded-t bg-primary transition-opacity duration-150 group-hover:opacity-75"
                      style={{ height: m[measure] > 0 ? `max(${(m[measure] / max) * 100}%, 2px)` : 0 }}
                    />
                  </div>
                  <span className="mt-1 text-[11px] text-muted-foreground">
                    {new Date(monthIso(m.key)).toLocaleDateString(numberLocale, { month: "short" })}
                  </span>
                  <span className="h-4 text-[11px] text-muted-foreground">
                    {(i === 0 || m.key.endsWith("-01")) && m.key.slice(0, 4)}
                  </span>
                </div>
              </TooltipTrigger>
              <TooltipContent>
                {monthLabel(monthIso(m.key))}: {format(m[measure])}
              </TooltipContent>
            </Tooltip>
          ))}
        </div>
      </div>
      <table className="sr-only">
        <caption>{t.stats.perMonth}</caption>
        <tbody>
          {months.map((m) => (
            <tr key={m.key}>
              <th scope="row">{monthLabel(monthIso(m.key))}</th>
              <td>{format(m[measure])}</td>
            </tr>
          ))}
        </tbody>
      </table>
    </section>
  );
}
