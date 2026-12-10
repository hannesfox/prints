import { ChevronDown } from "lucide-react";
import type { FacetValue } from "@/api/types";
import {
  DropdownMenu,
  DropdownMenuCheckboxItem,
  DropdownMenuContent,
  DropdownMenuTrigger,
} from "@/components/ui/dropdown-menu";
import { t } from "@/i18n/de";
import { chipClass } from "./chip";

interface Props {
  label: string;
  options: FacetValue[];
  selected: string[];
  onToggle: (value: string) => void;
}

/** Filter-Chip mit Mehrfachauswahl; ausgeblendet, wenn es nichts zu wählen gibt. */
export function MultiFilter({ label, options, selected, onToggle }: Props) {
  if (options.length === 0 && selected.length === 0) return null;
  // gewählte Werte, die (gerade) keine Treffer haben, trotzdem zeigen
  const all = [...options, ...selected.filter((s) => !options.some((o) => o.value === s)).map((value) => ({ value, count: 0 }))];
  return (
    <DropdownMenu>
      <DropdownMenuTrigger className={chipClass(selected.length > 0)}>
        {selected.length > 0 ? t.search.selected(label, selected.length) : label}
        <ChevronDown className="size-3.5 opacity-60" />
      </DropdownMenuTrigger>
      <DropdownMenuContent align="start" className="max-h-80 overflow-y-auto">
        {all.map((o) => (
          <DropdownMenuCheckboxItem
            key={o.value}
            checked={selected.includes(o.value)}
            onSelect={(e) => e.preventDefault()}
            onCheckedChange={() => onToggle(o.value)}
          >
            <span className="flex-1 truncate">{o.value}</span>
            <span className="ml-3 text-xs text-muted-foreground tabular-nums">{o.count}</span>
          </DropdownMenuCheckboxItem>
        ))}
      </DropdownMenuContent>
    </DropdownMenu>
  );
}
