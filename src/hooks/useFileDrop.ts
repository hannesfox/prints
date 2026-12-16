import { useEffect, useState } from "react";
import { toast } from "sonner";
import * as api from "@/api/commands";
import { onFileDrop } from "@/api/events";
import { dropSummary } from "@/lib/dropSummary";
import { errorMessage } from "@/lib/errors";
import { useDetailStore } from "@/store/detail";
import { t } from "@/i18n";

/**
 * Dateien/Ordner aus dem Dateimanager übernehmen. In der Detailansicht landen
 * sie im geöffneten Projekt, sonst wird je Datei/Ordner ein Projekt angelegt.
 * Liefert, ob gerade etwas über das Fenster gezogen wird.
 */
export function useFileDrop(enabled: boolean): boolean {
  const [dragging, setDragging] = useState(false);

  useEffect(() => {
    if (!enabled) return;
    const unlisten = onFileDrop((e) => {
      if (e.type === "enter" || e.type === "over") return setDragging(true);
      setDragging(false);
      if (e.type !== "drop" || e.paths.length === 0) return;
      const projectId = useDetailStore.getState().projectId;
      const id = toast.loading(t.drop.running);
      api
        .importDropped(e.paths, projectId)
        .then((report) => {
          const s = dropSummary(report);
          if (s.tone === "success") toast.success(s.text, { id });
          else toast.warning(s.text, { id, description: report.errors[0]?.message });
        })
        .catch((err: unknown) => toast.error(errorMessage(err), { id }));
    });
    return () => {
      setDragging(false);
      void unlisten.then((f) => f());
    };
  }, [enabled]);

  return dragging;
}
