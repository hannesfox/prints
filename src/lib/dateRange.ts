// Zeitraum-Filter → ISO-Grenzen (UTC) für das Backend. Tage gelten in lokaler Zeit.

export type DatePreset = "all" | "today" | "7d" | "30d" | "year" | "custom";

export interface IsoRange {
  from: string | null;
  to: string | null;
}

const startOfDay = (d: Date) => new Date(d.getFullYear(), d.getMonth(), d.getDate());
const addDays = (d: Date, n: number) => new Date(d.getFullYear(), d.getMonth(), d.getDate() + n);

/** „2026-12-10“ → lokaler Tagesbeginn */
export function parseLocalDate(s: string | null | undefined): Date | null {
  const m = s ? /^(\d{4})-(\d{2})-(\d{2})$/.exec(s) : null;
  if (!m) return null;
  const d = new Date(Number(m[1]), Number(m[2]) - 1, Number(m[3]));
  return Number.isNaN(d.getTime()) ? null : d;
}

/** Inklusive Tage `after`…`before` → [from, to) als ISO. */
export function dayRange(after: string | null, before: string | null): IsoRange {
  const a = parseLocalDate(after);
  const b = parseLocalDate(before);
  return { from: a ? a.toISOString() : null, to: b ? addDays(b, 1).toISOString() : null };
}

export function presetRange(preset: DatePreset, now = new Date(), custom: { from?: string; to?: string } = {}): IsoRange {
  const today = startOfDay(now);
  switch (preset) {
    case "today":
      return { from: today.toISOString(), to: null };
    case "7d":
      return { from: addDays(today, -6).toISOString(), to: null };
    case "30d":
      return { from: addDays(today, -29).toISOString(), to: null };
    case "year":
      return { from: new Date(now.getFullYear(), 0, 1).toISOString(), to: null };
    case "custom":
      return dayRange(custom.from ?? null, custom.to ?? null);
    default:
      return { from: null, to: null };
  }
}

/** Engster gemeinsamer Bereich zweier Bereiche. */
export function intersect(a: IsoRange, b: IsoRange): IsoRange {
  const max = (x: string | null, y: string | null) => (!x ? y : !y ? x : x > y ? x : y);
  const min = (x: string | null, y: string | null) => (!x ? y : !y ? x : x < y ? x : y);
  return { from: max(a.from, b.from), to: min(a.to, b.to) };
}
