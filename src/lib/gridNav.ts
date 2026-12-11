// Pfeiltasten-Navigation im (gruppierten) Raster.
import type { GridRow } from "./grouping";

export type NavKey = "ArrowLeft" | "ArrowRight" | "ArrowUp" | "ArrowDown" | "Home" | "End";

export interface NavTarget {
  id: string;
  /** Index der Zeile in `rows` (zum Hinscrollen) */
  rowIndex: number;
}

export const isNavKey = (key: string): key is NavKey =>
  ["ArrowLeft", "ArrowRight", "ArrowUp", "ArrowDown", "Home", "End"].includes(key);

/**
 * Nächste Kachel ausgehend von `currentId`. Links/Rechts laufen über
 * Zeilen- und Gruppengrenzen; Hoch/Runter springen in die vorige/nächste
 * Kachelzeile und behalten die Spalte (bei kürzeren Zeilen die letzte Kachel).
 * Ohne Auswahl wird die erste Kachel gewählt.
 */
export function navigate(rows: GridRow[], currentId: string | null, key: NavKey): NavTarget | null {
  const tileRows: { rowIndex: number; ids: string[] }[] = [];
  rows.forEach((r, rowIndex) => {
    if (r.kind === "tiles" && r.items.length > 0) tileRows.push({ rowIndex, ids: r.items.map((p) => p.id) });
  });
  if (tileRows.length === 0) return null;
  const first = { id: tileRows[0].ids[0], rowIndex: tileRows[0].rowIndex };
  const lastRow = tileRows[tileRows.length - 1];
  const last = { id: lastRow.ids[lastRow.ids.length - 1], rowIndex: lastRow.rowIndex };
  if (key === "Home") return first;
  if (key === "End") return last;

  let r = -1;
  let c = -1;
  if (currentId) {
    r = tileRows.findIndex((row) => row.ids.includes(currentId));
    if (r >= 0) c = tileRows[r].ids.indexOf(currentId);
  }
  if (r < 0) return first;

  const at = (ri: number, ci: number): NavTarget => ({ id: tileRows[ri].ids[ci], rowIndex: tileRows[ri].rowIndex });
  switch (key) {
    case "ArrowLeft":
      if (c > 0) return at(r, c - 1);
      return r > 0 ? at(r - 1, tileRows[r - 1].ids.length - 1) : at(r, c);
    case "ArrowRight":
      if (c < tileRows[r].ids.length - 1) return at(r, c + 1);
      return r < tileRows.length - 1 ? at(r + 1, 0) : at(r, c);
    case "ArrowUp":
      return r > 0 ? at(r - 1, Math.min(c, tileRows[r - 1].ids.length - 1)) : at(r, c);
    case "ArrowDown":
      return r < tileRows.length - 1 ? at(r + 1, Math.min(c, tileRows[r + 1].ids.length - 1)) : at(r, c);
  }
}
