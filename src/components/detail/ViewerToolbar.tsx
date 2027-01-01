import { Box, Camera } from "lucide-react";
import { cn } from "@/lib/utils";
import type { ViewPreset } from "@/store/detail";
import { t } from "@/i18n";

const VIEWS: { id: ViewPreset; label: string }[] = [
  { id: "front", label: t.viewer.viewFront },
  { id: "top", label: t.viewer.viewTop },
  { id: "iso", label: t.viewer.viewIso },
];

interface Props {
  view: ViewPreset;
  onView: (v: ViewPreset) => void;
  wireframe: boolean;
  /** Fehlt bei Druckbahnen: dort gibt es keine Flächen */
  onWireframe?: (on: boolean) => void;
  /** Aktuelle Ansicht als Titelbild übernehmen */
  onCapture?: () => void;
}

const chip = "rounded px-2 py-0.5 transition-colors duration-150";

export function ViewerToolbar({ view, onView, wireframe, onWireframe, onCapture }: Props) {
  return (
    <div className="flex items-center gap-2 text-xs">
      <div role="radiogroup" aria-label={t.viewer.view} className="flex rounded-md bg-muted/80 p-0.5 backdrop-blur">
        {VIEWS.map((v) => (
          <button
            key={v.id}
            type="button"
            role="radio"
            aria-checked={view === v.id}
            onClick={() => onView(v.id)}
            className={cn(chip, view === v.id ? "bg-background font-medium shadow-sm" : "text-muted-foreground hover:text-foreground")}
          >
            {v.label}
          </button>
        ))}
      </div>
      {onWireframe && (
        <button
          type="button"
          aria-pressed={wireframe}
          onClick={() => onWireframe(!wireframe)}
          className={cn(
            chip,
            "flex items-center gap-1 rounded-md bg-muted/80 py-1 backdrop-blur",
            wireframe ? "text-primary" : "text-muted-foreground hover:text-foreground",
          )}
        >
          <Box className="size-3.5" />
          {t.viewer.wireframe}
        </button>
      )}
      {onCapture && (
        <button
          type="button"
          onClick={onCapture}
          className={cn(
            chip,
            "flex items-center gap-1 rounded-md bg-muted/80 py-1 text-muted-foreground backdrop-blur hover:text-foreground",
          )}
        >
          <Camera className="size-3.5" />
          {t.cover.useView}
        </button>
      )}
    </div>
  );
}
