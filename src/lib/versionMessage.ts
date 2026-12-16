// Versionsnachrichten stehen (deutsch) in der Datenbank – für die Anzeige übersetzen.
import { type Messages, t } from "@/i18n";

const RESTORED = /^Wiederhergestellt aus Version (\d+)$/;

export function versionMessage(message: string, m: Messages = t): string {
  const mapped = m.versionMessages[message];
  if (mapped) return mapped;
  const restored = RESTORED.exec(message);
  if (restored) return m.restoredFromMessage(Number(restored[1]));
  return message;
}
