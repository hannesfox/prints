import { Clock, Weight } from "lucide-react";
import { useVersionMeta } from "@/hooks/useDetail";
import { formatBytes } from "@/lib/format";
import { isWeightEstimated, metaRows } from "@/lib/meta";
import { t } from "@/i18n";

/** Die wichtigsten Angaben stehen groß über den übrigen. */
const KEY_FACTS = [
  { key: "print_time_s", icon: Clock },
  { key: "weight_g", icon: Weight },
];

export function MetaPanel({ versionId, size }: { versionId: string | null; size: number | null }) {
  const { data: meta } = useVersionMeta(versionId);
  const all = meta ? metaRows(meta) : [];
  const facts = KEY_FACTS.flatMap((f) => all.filter((r) => r.key === f.key).map((r) => ({ ...r, Icon: f.icon })));
  const rows = all.filter((r) => !KEY_FACTS.some((f) => f.key === r.key));
  if (size !== null) rows.push({ key: "fileSize", label: t.meta.fileSize, value: formatBytes(size) });
  if (facts.length + rows.length === 0) return <p className="text-sm text-muted-foreground">{t.detail.noInfo}</p>;
  return (
    <>
      {facts.length > 0 && (
        <dl className="mb-3 flex gap-2">
          {facts.map(({ key, label, value, Icon }) => (
            <div key={key} className="min-w-0 flex-1 rounded-lg border bg-card px-3 py-2">
              <dt className="flex items-center gap-1.5 text-xs text-muted-foreground">
                <Icon className="size-3.5" aria-hidden />
                {label}
              </dt>
              <dd className="truncate text-lg font-semibold tabular-nums">{value}</dd>
            </div>
          ))}
        </dl>
      )}
      {meta && isWeightEstimated(meta) && (
        <p className="mb-3 text-xs text-muted-foreground">{t.meta.weightHint}</p>
      )}
      <dl className="grid grid-cols-[auto_1fr] gap-x-4 gap-y-1 text-sm">
        {rows.map((r) => (
          <div key={r.key} className="contents">
            <dt className="text-muted-foreground">{r.label}</dt>
            <dd className="min-w-0 truncate text-right" title={r.value}>
              {r.value}
            </dd>
          </div>
        ))}
      </dl>
    </>
  );
}
