import { useFacets } from "@/hooks/useAnnotations";
import { cn } from "@/lib/utils";
import { useSearchStore } from "@/store/search";

const MAX_TAGS = 30;

/** Tags mit Anzahl; Klick filtert (mehrere = alle müssen passen). */
export function SidebarTags() {
  const { data: facets } = useFacets();
  const { tags: selected, toggle } = useSearchStore();
  const tags = facets?.tags.slice(0, MAX_TAGS) ?? [];
  return (
    <ul className="space-y-0.5">
      {tags.map((tag) => {
        const on = selected.includes(tag.value);
        return (
          <li key={tag.value}>
            <button
              type="button"
              aria-pressed={on}
              onClick={() => toggle("tags", tag.value)}
              className={cn(
                "flex w-full items-center gap-2 rounded-md px-2 py-1 text-sm transition-colors duration-150",
                on ? "bg-sidebar-accent font-medium text-primary" : "hover:bg-sidebar-accent/60",
              )}
            >
              <span className="min-w-0 flex-1 truncate text-left">#{tag.value}</span>
              <span className="text-xs text-muted-foreground tabular-nums">{tag.count}</span>
            </button>
          </li>
        );
      })}
    </ul>
  );
}
