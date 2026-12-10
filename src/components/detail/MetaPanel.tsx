import { useVersionMeta } from "@/hooks/useDetail";
import { formatBytes } from "@/lib/format";
import { metaRows } from "@/lib/meta";
import { t } from "@/i18n/de";

export function MetaPanel({ versionId, size }: { versionId: string | null; size: number | null }) {
  const { data: meta } = useVersionMeta(versionId);
  const rows = meta ? metaRows(meta) : [];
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
