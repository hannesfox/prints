interface Item {
  key: string;
  label: string;
  value: number;
  text: string;
}

/** Waagrechte Balken mit Beschriftung, größter Wert zuerst. */
export function BarList({ title, items }: { title: string; items: Item[] }) {
  const shown = items.filter((i) => i.value > 0).sort((a, b) => b.value - a.value);
  const max = shown[0]?.value ?? 0;
  if (max <= 0) return null;
  return (
    <section className="rounded-xl border bg-card p-4">
      <h3 className="mb-3 text-sm font-medium">{title}</h3>
      <ul className="space-y-2.5">
        {shown.map((i) => (
          <li key={i.key} className="text-sm">
            <div className="mb-1 flex items-baseline justify-between gap-3">
              <span className="min-w-0 truncate" title={i.label}>
                {i.label}
              </span>
              <span className="shrink-0 text-muted-foreground tabular-nums">{i.text}</span>
            </div>
            <div aria-hidden className="h-2 rounded-r bg-primary" style={{ width: `max(${(i.value / max) * 100}%, 2px)` }} />
          </li>
        ))}
      </ul>
    </section>
  );
}
