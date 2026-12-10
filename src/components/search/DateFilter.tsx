import { CalendarDays, ChevronDown } from "lucide-react";
import {
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuRadioGroup,
  DropdownMenuRadioItem,
  DropdownMenuTrigger,
} from "@/components/ui/dropdown-menu";
import type { DatePreset } from "@/lib/dateRange";
import { useSearchStore } from "@/store/search";
import { t } from "@/i18n/de";
import { chipClass } from "./chip";

const PRESETS: DatePreset[] = ["all", "today", "7d", "30d", "year", "custom"];

export function DateFilter() {
  const { datePreset, setDatePreset, customFrom, customTo, setCustom } = useSearchStore();
  const active = datePreset !== "all";
  const dateInput = "h-7 rounded-md border bg-background px-2 text-xs";
  return (
    <>
      <DropdownMenu>
        <DropdownMenuTrigger className={chipClass(active)} aria-label={t.search.period}>
          <CalendarDays className="size-3.5" />
          {active ? t.search.periods[datePreset] : t.search.period}
          <ChevronDown className="size-3.5 opacity-60" />
        </DropdownMenuTrigger>
        <DropdownMenuContent align="start">
          <DropdownMenuRadioGroup value={datePreset} onValueChange={(v) => setDatePreset(v as DatePreset)}>
            {PRESETS.map((p) => (
              <DropdownMenuRadioItem key={p} value={p}>
                {t.search.periods[p]}
              </DropdownMenuRadioItem>
            ))}
          </DropdownMenuRadioGroup>
        </DropdownMenuContent>
      </DropdownMenu>
      {datePreset === "custom" && (
        <span className="flex shrink-0 items-center gap-1 text-xs text-muted-foreground">
          <input
            type="date"
            aria-label={t.search.from}
            className={dateInput}
            value={customFrom}
            max={customTo || undefined}
            onChange={(e) => setCustom(e.target.value, customTo)}
          />
          –
          <input
            type="date"
            aria-label={t.search.to}
            className={dateInput}
            value={customTo}
            min={customFrom || undefined}
            onChange={(e) => setCustom(customFrom, e.target.value)}
          />
        </span>
      )}
    </>
  );
}
