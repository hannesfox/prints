import { isAppError } from "@/api/types";
import { t } from "@/i18n";

/** Fehler aus invoke() o. Ä. in eine anzeigbare Nachricht umwandeln.
 *  Backend-Texte sind deutsch; andere Sprachen übersetzen über den Fehlercode. */
export function errorMessage(error: unknown): string {
  if (isAppError(error)) return t.errors[error.code] ?? error.message;
  if (error instanceof Error) return error.message;
  if (typeof error === "string") return error;
  return t.common.unknownError;
}
