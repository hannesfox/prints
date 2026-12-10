import { cn } from "@/lib/utils";
import { useSearchStore } from "@/store/search";
import { type GroupBy, useUiStore } from "@/store/ui";
import { t } from "@/i18n/de";

const OPTIONS: { id: GroupBy; label: string }[] = [
  { id: "created", label: t.library.groupCreated },
  { id: "updated", label: t.library.groupUpdated },
];

export function GroupToggle() {
  const { groupBy, setGroupBy, filter } = useUiStore();
  const sort = useSearchStore((s) => s.sort);
  // Bei Sortierung nach Name, Druckzeit … gibt es keine Monatsgruppen.
  if (sort === "nameAsc" || sort === "printTimeDesc" || sort === "versionsDesc") return null;
  // „Zuletzt geändert“ gruppiert immer nach Änderungsdatum.
  const active = filter === "recent" ? "updated" : groupBy;
  return (
    <div role="radiogroup" aria-label={t.library.groupBy} className="flex rounded-md bg-muted p-0.5 text-xs">
      {OPTIONS.map((o) => (
        <button
          key={o.id}
          type="button"
          role="radio"
          aria-checked={active === o.id}
          disabled={filter === "recent"}
          onClick={() => setGroupBy(o.id)}
          className={cn(
            "rounded px-2 py-0.5 transition-colors duration-150 disabled:opacity-60",
            active === o.id ? "bg-background font-medium shadow-sm" : "text-muted-foreground hover:text-foreground",
          )}
        >
          {o.label}
        </button>
      ))}
    </div>
  );
}
