// Welche Version hat der Nutzer zuletzt gesehen? (localStorage)
const KEY = "prints-last-seen-version";
/** Ersteinrichtung: keine Neuerungen zeigen, nur die Version merken. */
export const FIRST_RUN = "first-run";

export function readLastSeen(): string | null {
  try {
    return localStorage.getItem(KEY);
  } catch {
    return null;
  }
}

export function writeLastSeen(value: string): void {
  try {
    localStorage.setItem(KEY, value);
  } catch {
    // ohne localStorage erscheint der Dialog evtl. erneut – harmlos
  }
}

/** Beim ersten Start (Einrichtungsassistent) aufrufen. */
export function markFirstRun(): void {
  if (readLastSeen() === null) writeLastSeen(FIRST_RUN);
}

/**
 * Ab welcher Version Neuerungen zeigen? `null` = nichts zeigen.
 * Ohne Eintrag (Update von einer Version vor dieser Funktion) gilt die
 * Vorversion als gesehen, damit die aktuellen Neuerungen erscheinen.
 */
export function showFrom(lastSeen: string | null, current: string): string | null {
  if (lastSeen === FIRST_RUN) return null;
  if (lastSeen === null) return "0.4.0";
  return lastSeen === current ? null : lastSeen;
}
