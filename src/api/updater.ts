// Einziger Ort für Aufrufe der Updater-/Process-Plugins.
import { getVersion } from "@tauri-apps/api/app";
import { relaunch } from "@tauri-apps/plugin-process";
import { check, type Update } from "@tauri-apps/plugin-updater";

export type { Update };

/** Fortschritt beim Herunterladen in Bytes; `total` fehlt, wenn der Server keine Größe meldet. */
export interface DownloadProgress {
  downloaded: number;
  total: number | null;
}

export const appVersion = () => getVersion();

/** Fragt `latest.json` des neuesten GitHub-Releases ab; `null` = schon aktuell. */
export const checkForUpdate = () => check({ timeout: 30_000 });

/** Lädt das Update, prüft die Signatur und installiert es. */
export async function downloadAndInstall(update: Update, onProgress: (p: DownloadProgress) => void) {
  let downloaded = 0;
  let total: number | null = null;
  await update.downloadAndInstall((event) => {
    if (event.event === "Started") {
      total = event.data.contentLength ?? null;
    } else if (event.event === "Progress") {
      downloaded += event.data.chunkLength;
    }
    onProgress({ downloaded, total });
  });
}

export const restartApp = () => relaunch();
