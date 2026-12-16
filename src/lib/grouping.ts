// Gruppierung des Bibliotheksrasters nach Monat (lokale Zeit) und Aufteilung in Zeilen.
import { format } from "date-fns";
import { dateLocale, t } from "@/i18n";
import type { ProjectSummary } from "@/api/types";

export type DateField = "createdAt" | "updatedAt";

export type GridRow =
  | { kind: "header"; key: string; label: string; count: number }
  | { kind: "tiles"; key: string; items: ProjectSummary[] };

/** „2026-12“ in lokaler Zeit. */
export function monthKey(iso: string): string {
  const d = new Date(iso);
  return `${d.getFullYear()}-${String(d.getMonth() + 1).padStart(2, "0")}`;
}

/** „Dezember 2026“ */
export function monthLabel(iso: string): string {
  return format(new Date(iso), t.library.monthFormat, { locale: dateLocale });
}

/**
 * Teilt die (bereits nach `field` sortierten) Projekte in Monatsgruppen und
 * jede Gruppe in Zeilen zu `columns` Kacheln.
 */
export function buildRows(items: ProjectSummary[], columns: number, field: DateField | null): GridRow[] {
  const rows: GridRow[] = [];
  const cols = Math.max(1, Math.floor(columns));
  if (field === null) {
    // Sortierung nach Name, Druckzeit … → keine Monatsgruppen
    for (let k = 0; k < items.length; k += cols) {
      rows.push({ kind: "tiles", key: `r-${k}`, items: items.slice(k, k + cols) });
    }
    return rows;
  }
  let i = 0;
  while (i < items.length) {
    const key = monthKey(items[i][field]);
    let j = i;
    while (j < items.length && monthKey(items[j][field]) === key) j++;
    rows.push({ kind: "header", key: `h-${key}`, label: monthLabel(items[i][field]), count: j - i });
    for (let k = i; k < j; k += cols) {
      rows.push({ kind: "tiles", key: `r-${key}-${k - i}`, items: items.slice(k, Math.min(k + cols, j)) });
    }
    i = j;
  }
  return rows;
}

/** Index der Überschrift, zu der Zeile `index` gehört (für klebende Überschriften). */
export function headerIndexFor(rows: GridRow[], index: number): number {
  for (let i = Math.min(index, rows.length - 1); i >= 0; i--) {
    if (rows[i].kind === "header") return i;
  }
  return -1;
}

/** Kurzes Datum für Kacheln: „10. Dez. 2026“ bzw. „Dec 10, 2026“ */
export function tileDate(iso: string): string {
  return format(new Date(iso), t.library.tileDateFormat, { locale: dateLocale });
}
