import { useEffect, useState } from "react";
import { appVersion } from "@/api/updater";
import { language } from "@/i18n";
import { notesSince, type ShownNotes } from "@/whatsnew/releaseNotes";
import { readLastSeen, showFrom, writeLastSeen } from "@/whatsnew/seen";

/**
 * Nach einem Update einmalig die Neuerungen seit der zuletzt gesehenen
 * Version liefern. `dismiss` merkt die aktuelle Version als gesehen.
 */
export function useWhatsNew() {
  const [state, setState] = useState<{ version: string; notes: ShownNotes[] } | null>(null);

  useEffect(() => {
    let cancelled = false;
    appVersion()
      .then((current) => {
        if (cancelled) return;
        const from = showFrom(readLastSeen(), current);
        const notes = from ? notesSince(from, current, language) : [];
        if (notes.length > 0) setState({ version: current, notes });
        else writeLastSeen(current);
      })
      .catch(() => {});
    return () => {
      cancelled = true;
    };
  }, []);

  const dismiss = () => {
    if (state) writeLastSeen(state.version);
    setState(null);
  };
  return { whatsNew: state, dismiss };
}
