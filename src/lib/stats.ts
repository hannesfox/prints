// Auswertung der Statistikzeilen fürs Diagramm.
import type { StatRow } from "@/api/types";

export type Measure = "time" | "weight";

export interface Bucket {
  key: string;
  weight: number;
  time: number;
}

/** Nach Schlüssel zusammenfassen, in Reihenfolge des ersten Auftretens. */
export function sumBy(rows: StatRow[], key: (r: StatRow) => string): Bucket[] {
  const map = new Map<string, Bucket>();
  for (const r of rows) {
    const k = key(r);
    const b = map.get(k) ?? { key: k, weight: 0, time: 0 };
    b.weight += r.weightG;
    b.time += r.printTimeS;
    map.set(k, b);
  }
  return [...map.values()];
}

/** Lücken zwischen erstem und letztem Monat mit leeren Monaten füllen. */
export function fillMonths(buckets: Bucket[]): Bucket[] {
  const byKey = new Map(buckets.filter((b) => /^\d{4}-\d{2}$/.test(b.key)).map((b) => [b.key, b]));
  const keys = [...byKey.keys()].sort();
  if (keys.length === 0) return [];
  const out: Bucket[] = [];
  let [y, m] = keys[0].split("-").map(Number);
  const last = keys[keys.length - 1];
  for (;;) {
    const key = `${y}-${String(m).padStart(2, "0")}`;
    out.push(byKey.get(key) ?? { key, weight: 0, time: 0 });
    if (key >= last) return out;
    if (++m > 12) [y, m] = [y + 1, 1];
  }
}
