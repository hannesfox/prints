import { useEffect } from "react";
import { listThumbnailJobs } from "@/api/commands";
import { onImportFinished, onThumbnailNeeded } from "@/api/events";

const PAGE = 50;

/** Rendert fehlende Vorschaubilder im Hintergrund (einmal in der App-Wurzel). */
export function useThumbnailRenderer(libraryId: string | null | undefined) {
  useEffect(() => {
    if (!libraryId) return;
    let cancelled = false;
    let timer: ReturnType<typeof setTimeout> | undefined;
    let running = false;

    // three.js erst laden, wenn es wirklich etwas zu rendern gibt.
    const pull = async () => {
      if (running || cancelled) return;
      running = true;
      try {
        for (;;) {
          const jobs = await listThumbnailJobs(PAGE);
          if (cancelled || jobs.length === 0) break;
          const { thumbnailQueue } = await import("@/three/thumbnailJobs");
          const added = thumbnailQueue.add(jobs);
          await thumbnailQueue.whenIdle();
          // Nichts Neues angenommen (alles schon versucht) → nicht endlos fragen.
          if (jobs.length < PAGE || added === 0) break;
        }
      } catch (e) {
        console.warn("Vorschaubild-Aufträge nicht geladen", e);
      } finally {
        running = false;
      }
    };
    const schedule = () => {
      clearTimeout(timer);
      timer = setTimeout(() => void pull(), 400);
    };

    schedule();
    const subs = [onThumbnailNeeded(schedule), onImportFinished(schedule)];
    return () => {
      cancelled = true;
      clearTimeout(timer);
      subs.forEach((p) => p.then((u) => u()));
    };
  }, [libraryId]);
}
