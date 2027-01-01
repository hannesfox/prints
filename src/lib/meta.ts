// Anzeige der normalisierten Metadaten (Schlüssel aus dem Backend, siehe formats/*).
import { numberLocale, t } from "@/i18n";
import { formatPrintTime, formatWeight } from "./format";

export interface MetaRow {
  key: string;
  label: string;
  value: string;
}

const ORDER = [
  "print_time_s",
  "weight_g",
  "filament_type",
  "printer",
  "slicer",
  "plates",
  "size",
  "triangles",
  "title",
  "designer",
  "step_name",
  "step_system",
  "step_description",
] as const;

const num = (v: number, digits = 0) =>
  v.toLocaleString(numberLocale, { minimumFractionDigits: digits, maximumFractionDigits: digits });

const labels = t.meta as Record<string, string>;

export function metaLabel(key: string): string {
  return labels[key] ?? key;
}

/** Einzelwert formatieren (auch für den Versionsvergleich). */
export function formatMetaValue(key: string, value: string): string {
  const n = Number(value);
  switch (key) {
    case "print_time_s":
      return Number.isFinite(n) ? formatPrintTime(n) : value;
    case "weight_g":
      return Number.isFinite(n) ? formatWeight(n) : value;
    case "weight_est_g":
      return Number.isFinite(n) ? formatWeight(n, true) : value;
    case "triangles":
    case "plates":
      return Number.isFinite(n) ? num(n) : value;
    case "size_x_mm":
    case "size_y_mm":
    case "size_z_mm":
      return Number.isFinite(n) ? `${num(n, 1)} mm` : value;
    default:
      return value;
  }
}

/** Hat der Slicer kein Gewicht gespeichert, sodass nur die Schätzung bleibt? */
export const isWeightEstimated = (meta: Record<string, string>) => !meta.weight_g && !!meta.weight_est_g;

/** Metadaten → geordnete Zeilen; Maße werden zu „B × T × H mm“ zusammengefasst. */
export function metaRows(meta: Record<string, string>): MetaRow[] {
  const m: Record<string, string> = { ...meta };
  const dims = ["size_x_mm", "size_y_mm", "size_z_mm"].map((k) => Number(m[k]));
  if (dims.every((d) => Number.isFinite(d) && d > 0)) {
    m.size = `${dims.map((d) => num(d, 1)).join(" × ")} mm`;
  }
  const rows: MetaRow[] = [];
  // Ohne Angabe des Slicers steht die Schätzung an der Stelle des Gewichts.
  if (!m.weight_g && m.weight_est_g) m.weight_g = m.weight_est_g;
  const estimated = isWeightEstimated(meta);
  for (const key of ORDER) {
    const value = m[key];
    if (value === undefined || value === "") continue;
    rows.push({ key, label: metaLabel(key), value: key === "size" ? value : formatMetaValue(key === "weight_g" && estimated ? "weight_est_g" : key, value) });
  }
  return rows;
}
