// Verbindet Warteschlange, Loader, Offscreen-Renderer und Backend.
import { readModelBytes, reportThumbnailFailed, saveRenderedThumbnail } from "@/api/commands";
import type { ThumbnailJob } from "@/api/types";
import { disposeObject, parseModel } from "./loaders";
import { renderThumbnail } from "./renderThumbnail";
import { ThumbnailQueue } from "./thumbnailQueue";

/** Größere Dateien bekommen kein gerendertes Bild (Speicher/Zeit). */
export const RENDER_MAX_BYTES = 150 * 1024 * 1024;

async function renderJob(job: ThumbnailJob) {
  if (job.size > RENDER_MAX_BYTES) throw new Error("Datei zu groß für ein Vorschaubild");
  const bytes = await readModelBytes(job.versionId);
  const model = await parseModel(bytes, job.kind);
  try {
    const png = await renderThumbnail(model);
    await saveRenderedThumbnail(job.versionId, png);
  } finally {
    disposeObject(model.object);
  }
}

export const thumbnailQueue = new ThumbnailQueue({
  render: renderJob,
  fail: async (job, error) => {
    console.warn("Vorschaubild nicht gerendert", job.versionId, error);
    await reportThumbnailFailed(job.versionId);
  },
  concurrency: 2,
});
