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
