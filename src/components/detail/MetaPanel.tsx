import { useVersionMeta } from "@/hooks/useDetail";
import { formatBytes } from "@/lib/format";
import { formatMoney, materialCost } from "@/lib/cost";
import { metaRows } from "@/lib/meta";
import { useSettings } from "@/hooks/useSettings";
import { t } from "@/i18n";

export function MetaPanel({ versionId, size }: { versionId: string | null; size: number | null }) {
  const { data: meta } = useVersionMeta(versionId);
  const { data: settings } = useSettings();
  const rows = meta ? metaRows(meta) : [];
  const cost = meta ? materialCost(Number(meta.weight_g), meta.filament_type ?? "", settings) : null;
  if (cost !== null && settings) {
    const at = rows.findIndex((r) => r.key === "weight_g") + 1;
    rows.splice(at, 0, { key: "cost", label: t.costs.title, value: formatMoney(cost, settings.currency) });
  }
  if (size !== null) rows.push({ key: "fileSize", label: t.meta.fileSize, value: formatBytes(size) });
  if (rows.length === 0) return <p className="text-sm text-muted-foreground">{t.detail.noInfo}</p>;
  return (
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
  );
}
