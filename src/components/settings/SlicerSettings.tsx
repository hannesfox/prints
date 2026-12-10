import { Plus, RefreshCw, Trash2 } from "lucide-react";
import type { FileKind } from "@/api/types";
import { Button } from "@/components/ui/button";
import { useSettings, useUpdateSettings } from "@/hooks/useSettings";
import { useAddCustomSlicer, useRemoveSlicer, useRescanSlicers, useSlicers } from "@/hooks/useSlicers";
import { t } from "@/i18n/de";

const KINDS: { id: FileKind; label: string }[] = [
  { id: "3mf", label: "3MF" },
  { id: "stl", label: "STL" },
  { id: "step", label: "STEP" },
];

export function SlicerSettings() {
  const { data: slicers = [] } = useSlicers();
  const { data: settings } = useSettings();
  const update = useUpdateSettings();
  const add = useAddCustomSlicer();
  const remove = useRemoveSlicer();
  const rescan = useRescanSlicers();
  const defaults = settings?.defaultSlicers ?? {};

  const setDefault = (kind: FileKind, id: string) => {
    const next = { ...defaults };
    if (id) next[kind] = id;
    else delete next[kind];
    update.mutate({ defaultSlicers: next });
  };

  return (
    <div className="space-y-4 text-sm">
      {slicers.length === 0 ? (
        <p className="text-muted-foreground">{t.slicer.none}</p>
      ) : (
        <ul className="divide-y rounded-lg border">
          {slicers.map((s) => (
            <li key={s.id} className="flex items-center gap-3 px-3 py-2">
              <div className="min-w-0 flex-1">
                <p className="font-medium">{s.name}</p>
                <p className="truncate text-xs text-muted-foreground" title={s.path}>
                  {s.detected ? t.slicer.detected : t.slicer.custom} · {s.path}
                </p>
              </div>
              {!s.detected && (
                <Button size="icon-sm" variant="ghost" aria-label={t.slicer.remove(s.name)} onClick={() => remove.mutate(s.id)}>
                  <Trash2 />
                </Button>
              )}
            </li>
          ))}
        </ul>
      )}
      <div className="flex gap-2">
        <Button size="sm" variant="secondary" onClick={() => add.mutate()} disabled={add.isPending}>
          <Plus />
          {t.slicer.add}
        </Button>
        <Button size="sm" variant="ghost" onClick={() => rescan.mutate()} disabled={rescan.isPending}>
          <RefreshCw />
          {t.slicer.rescan}
        </Button>
      </div>
      {slicers.length > 0 && (
        <fieldset className="space-y-2">
          <legend className="mb-1 font-medium">{t.slicer.defaults}</legend>
          {KINDS.map((k) => (
            <label key={k.id} className="flex items-center justify-between gap-3">
              <span className="text-muted-foreground">{k.label}</span>
              <select
                className="h-8 w-56 rounded-md border bg-background px-2"
                aria-label={t.slicer.defaultFor(k.label)}
                value={defaults[k.id] ?? ""}
                onChange={(e) => setDefault(k.id, e.target.value)}
              >
                <option value="">{t.slicer.automatic}</option>
                {slicers.map((s) => (
                  <option key={s.id} value={s.id}>
                    {s.name}
                  </option>
                ))}
              </select>
            </label>
          ))}
        </fieldset>
      )}
    </div>
  );
}
