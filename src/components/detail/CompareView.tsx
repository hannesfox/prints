import { useMemo } from "react";
import { X } from "lucide-react";
import type { FileKind, VersionInfo } from "@/api/types";
import { Button } from "@/components/ui/button";
import { useCompare } from "@/hooks/useDetail";
import { formatMetaValue, metaLabel } from "@/lib/meta";
import { cn } from "@/lib/utils";
import { CameraLink } from "@/three/cameraLink";
import { t } from "@/i18n/de";
import { ModelViewer } from "./ModelViewer";

interface Props {
  a: VersionInfo;
  b: VersionInfo;
  kind: FileKind;
  onClose: () => void;
}

/** Zwei Versionen nebeneinander (synchronisierte Kamera) + Metadaten-Diff. */
export function CompareView({ a, b, kind, onClose }: Props) {
  // ältere links
  const [left, right] = a.number < b.number ? [a, b] : [b, a];
  const link = useMemo(() => new CameraLink(), []);
  const { data: diff } = useCompare(left.id, right.id);
  const changed = diff?.entries.filter((e) => e.changed) ?? [];

  return (
    <div className="flex h-full flex-col">
      <div className="flex items-center gap-2 border-b px-4 py-2">
        <h3 className="text-sm font-semibold">{t.versions.compareTitle(left.number, right.number)}</h3>
        <Button size="icon-sm" variant="ghost" className="ml-auto" aria-label={t.versions.compareClose} onClick={onClose}>
          <X />
        </Button>
      </div>
      <div className="grid min-h-0 flex-1 grid-cols-2 divide-x">
        {[left, right].map((v) => (
          <div key={v.id} className="relative min-h-0">
            <span className="absolute top-3 left-3 z-10 rounded-md bg-muted/80 px-2 py-0.5 text-xs font-semibold">v{v.number}</span>
            <ModelViewer versionId={v.id} kind={kind} link={link} toolbar={false} />
          </div>
        ))}
      </div>
      <div className="max-h-[35%] overflow-auto border-t px-4 py-3 text-sm">
        {diff?.sameContent ? (
          <p className="text-muted-foreground">{t.versions.sameContent}</p>
        ) : changed.length === 0 ? (
          <p className="text-muted-foreground">{t.versions.noDifferences}</p>
        ) : (
          <table className="w-full">
            <thead className="text-left text-xs text-muted-foreground">
              <tr>
                <th className="py-1 font-normal">{t.versions.property}</th>
                <th className="py-1 font-normal">v{left.number}</th>
                <th className="py-1 font-normal">v{right.number}</th>
              </tr>
            </thead>
            <tbody>
              {changed.map((e) => {
                // Diff ist (a, b) = (left, right), da wir links die ältere übergeben
                return (
                  <tr key={e.key} className="border-t">
                    <td className="py-1 text-muted-foreground">{metaLabel(e.key)}</td>
                    <td className="py-1">{e.a !== null ? formatMetaValue(e.key, e.a) : "–"}</td>
                    <td className={cn("py-1 font-medium")}>{e.b !== null ? formatMetaValue(e.key, e.b) : "–"}</td>
                  </tr>
                );
              })}
            </tbody>
          </table>
        )}
      </div>
    </div>
  );
}
