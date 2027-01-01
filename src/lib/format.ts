// Formatierer für Anzeigewerte.
import { numberLocale, t } from "@/i18n";

/** Druckzeit in Sekunden → „1 h 42 min“, „35 min“, „< 1 min“. */
export function formatPrintTime(seconds: number): string {
  if (!Number.isFinite(seconds) || seconds < 0) return "–";
  const totalMinutes = Math.round(seconds / 60);
  if (totalMinutes < 1) return "< 1 min";
  const days = Math.floor(totalMinutes / 1440);
  const hours = Math.floor((totalMinutes % 1440) / 60);
  const minutes = totalMinutes % 60;
  const parts: string[] = [];
  if (days) parts.push(`${days} d`);
  if (hours) parts.push(`${hours} h`);
  if (minutes && !days) parts.push(`${minutes} min`);
  return parts.join(" ");
}

/** Gewicht in Gramm → „8,4 g“, „142 g“, „1,24 kg“. */
export function formatWeight(grams: number, estimated = false): string {
  if (!Number.isFinite(grams) || grams < 0) return "–";
  if (estimated) return `≈ ${formatWeight(grams)}`;
  const [value, unit, digits] = grams >= 1000 ? [grams / 1000, "kg", 2] : [grams, "g", grams < 100 ? 1 : 0];
  return `${value.toLocaleString(numberLocale, { maximumFractionDigits: digits })} ${unit}`;
}

const byteUnits = ["B", "KB", "MB", "GB", "TB"] as const;

/** Bytes → „1,4 MB“ (Zahlenformat der Oberflächensprache, Basis 1024). */
export function formatBytes(bytes: number): string {
  if (!Number.isFinite(bytes) || bytes < 0) return "–";
  let value = bytes;
  let unit = 0;
  while (value >= 1024 && unit < byteUnits.length - 1) {
    value /= 1024;
    unit++;
  }
  const digits = unit === 0 || value >= 100 ? 0 : 1;
  return `${value.toLocaleString(numberLocale, {
    minimumFractionDigits: digits,
    maximumFractionDigits: digits,
  })} ${byteUnits[unit]}`;
}

const time = (d: Date) => d.toLocaleTimeString(numberLocale, { hour: "2-digit", minute: "2-digit" });

/** Versionszeitpunkt: „heute 16:20“, „gestern 09:05“, sonst „10. Dez. 2026, 16:20“ (lokale Zeit). */
export function formatVersionDate(iso: string, now: Date = new Date(), words = { today: t.versions.today, yesterday: t.versions.yesterday }): string {
  const d = new Date(iso);
  if (Number.isNaN(d.getTime())) return "–";
  const startOfDay = (x: Date) => new Date(x.getFullYear(), x.getMonth(), x.getDate()).getTime();
  const days = Math.round((startOfDay(now) - startOfDay(d)) / 86_400_000);
  if (days === 0) return `${words.today} ${time(d)}`;
  if (days === 1) return `${words.yesterday} ${time(d)}`;
  const date = d.toLocaleDateString(numberLocale, { day: "numeric", month: "short", year: "numeric" });
  return `${date}, ${time(d)}`;
}
