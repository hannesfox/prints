import { cn } from "@/lib/utils";
import { t } from "@/i18n/de";

/** Platten-Auswahl für 3MF-Projekte mit mehreren Platten. */
export function PlateTabs({
  plates,
  value,
  onChange,
}: {
  plates: number[];
  value: number | null;
  onChange: (plate: number | null) => void;
}) {
  const options: { id: number | null; label: string }[] = [
    { id: null, label: t.viewer.allPlates },
    ...plates.map((p) => ({ id: p, label: t.viewer.plate(p) })),
  ];
  return (
    <div
      role="tablist"
      aria-label={t.viewer.plates}
      className="absolute bottom-14 left-3 flex max-w-[calc(100%-1.5rem)] gap-1 overflow-x-auto rounded-lg bg-background/80 p-1 shadow-sm ring-1 ring-border/60 backdrop-blur"
    >
      {options.map((o) => (
        <button
          key={o.id ?? "all"}
          type="button"
          role="tab"
          aria-selected={value === o.id}
          onClick={() => onChange(o.id)}
          className={cn(
            "shrink-0 rounded-md px-2 py-1 text-xs transition-colors duration-150",
            value === o.id ? "bg-primary text-primary-foreground" : "hover:bg-muted",
          )}
        >
          {o.label}
        </button>
      ))}
    </div>
  );
}
