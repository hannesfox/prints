import { isAppError } from "@/api/types";
import { t } from "@/i18n/de";

/** Fehler aus invoke() o. Ä. in eine anzeigbare Nachricht umwandeln. */
export function errorMessage(error: unknown): string {
  if (isAppError(error)) return error.message;
  if (error instanceof Error) return error.message;
  if (typeof error === "string") return error;
  return t.common.unknownError;
}
