import { Slider } from "@/components/ui/slider";
import { MAX_COLUMNS, MIN_COLUMNS, useUiStore } from "@/store/ui";
import { t } from "@/i18n/de";

/** Rechts = größere Kacheln = weniger Spalten. */
export function ZoomSlider() {
  const { columns, setColumns } = useUiStore();
  const value = MAX_COLUMNS + MIN_COLUMNS - columns;
  return (
    <Slider
      className="w-28"
      min={MIN_COLUMNS}
      max={MAX_COLUMNS}
      step={1}
      value={[value]}
      onValueChange={([v]) => setColumns(MAX_COLUMNS + MIN_COLUMNS - v)}
      aria-label={t.library.zoom}
    />
  );
}
