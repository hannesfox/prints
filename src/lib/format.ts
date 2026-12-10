// Formatierer für Anzeigewerte.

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

const byteUnits = ["B", "KB", "MB", "GB", "TB"] as const;

/** Bytes → „1,4 MB“ (deutsches Zahlenformat, Basis 1024). */
export function formatBytes(bytes: number): string {
  if (!Number.isFinite(bytes) || bytes < 0) return "–";
  let value = bytes;
  let unit = 0;
  while (value >= 1024 && unit < byteUnits.length - 1) {
    value /= 1024;
    unit++;
  }
  const digits = unit === 0 || value >= 100 ? 0 : 1;
  return `${value.toLocaleString("de-DE", {
    minimumFractionDigits: digits,
    maximumFractionDigits: digits,
  })} ${byteUnits[unit]}`;
}

const time = (d: Date) => d.toLocaleTimeString("de-DE", { hour: "2-digit", minute: "2-digit" });

/** Versionszeitpunkt: „heute 16:20“, „gestern 09:05“, sonst „10. Dez. 2026, 16:20“ (lokale Zeit). */
export function formatVersionDate(iso: string, now: Date = new Date(), words = { today: "heute", yesterday: "gestern" }): string {
  const d = new Date(iso);
  if (Number.isNaN(d.getTime())) return "–";
  const startOfDay = (x: Date) => new Date(x.getFullYear(), x.getMonth(), x.getDate()).getTime();
  const days = Math.round((startOfDay(now) - startOfDay(d)) / 86_400_000);
  if (days === 0) return `${words.today} ${time(d)}`;
  if (days === 1) return `${words.yesterday} ${time(d)}`;
  const date = d.toLocaleDateString("de-DE", { day: "numeric", month: "short", year: "numeric" });
  return `${date}, ${time(d)}`;
}
