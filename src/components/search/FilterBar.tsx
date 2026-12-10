import { Heart, X } from "lucide-react";
import { useFacets } from "@/hooks/useAnnotations";
import { hasActiveFilters, useSearchStore } from "@/store/search";
import { useUiStore } from "@/store/ui";
import { t } from "@/i18n/de";
import { chipClass } from "./chip";
import { DateFilter } from "./DateFilter";
import { MultiFilter } from "./MultiFilter";

/** Filter-Chips unter der Kopfzeile. */
export function FilterBar() {
  const s = useSearchStore();
  const { filter, setFilter, kinds } = useUiStore();
  const { data: facets } = useFacets();
  const favorites = filter === "favorites";
  const active = hasActiveFilters(s) || favorites || kinds.length > 0;

  return (
    <div role="toolbar" aria-label={t.search.label} className="flex items-center gap-1.5 overflow-x-auto border-b px-4 py-2">
      <DateFilter />
      <MultiFilter label={t.search.tags} options={facets?.tags ?? []} selected={s.tags} onToggle={(v) => s.toggle("tags", v)} />
      <MultiFilter
        label={t.search.printers}
        options={facets?.printers ?? []}
        selected={s.printers}
        onToggle={(v) => s.toggle("printers", v)}
      />
      <MultiFilter
        label={t.search.filaments}
        options={facets?.filaments ?? []}
        selected={s.filaments}
        onToggle={(v) => s.toggle("filaments", v)}
      />
      <MultiFilter
        label={t.search.slicers}
        options={facets?.slicers ?? []}
        selected={s.slicers}
        onToggle={(v) => s.toggle("slicers", v)}
      />
      <button
        type="button"
        aria-pressed={favorites}
        className={chipClass(favorites)}
        onClick={() => setFilter(favorites ? "all" : "favorites")}
      >
        <Heart className={favorites ? "size-3.5 fill-current" : "size-3.5"} />
        {t.search.favorites}
      </button>
      {active && <ResetButton />}
    </div>
  );
}

export function ResetButton() {
  const reset = () => {
    useSearchStore.getState().reset();
    const ui = useUiStore.getState();
    if (ui.filter === "favorites") ui.setFilter("all");
    ui.kinds.forEach((k) => ui.toggleKind(k));
  };
  return (
    <button type="button" onClick={reset} className="ml-1 inline-flex shrink-0 items-center gap-1 text-xs text-muted-foreground hover:text-foreground">
      <X className="size-3.5" />
      {t.search.reset}
    </button>
  );
}
