// Typisierte Event-Listener (Backend → Frontend).
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import { getCurrentWebview } from "@tauri-apps/api/webview";
import type { AppError, BackupProgress, BackupReport, ImportProgress, ImportReport, ThumbnailEvent } from "./types";

export interface LibraryChangedPayload {
  projectIds: string[];
}

export const onLibraryChanged = (
  handler: (payload: LibraryChangedPayload) => void,
): Promise<UnlistenFn> =>
  listen<LibraryChangedPayload>("library://changed", (e) => handler(e.payload));

export const onImportProgress = (
  handler: (payload: ImportProgress) => void,
): Promise<UnlistenFn> =>
  listen<ImportProgress>("import://progress", (e) => handler(e.payload));

export const onImportFinished = (
  handler: (payload: ImportReport) => void,
): Promise<UnlistenFn> =>
  listen<ImportReport>("import://finished", (e) => handler(e.payload));

export interface NewVersionPayload {
  projectId: string;
  fileName: string;
  number: number;
  /** Gesetzt, wenn die Datei nur über ihren Namen zugeordnet wurde */
  matchedVersionId: string | null;
}

export interface NewProjectPayload {
  projectId: string;
  name: string;
}

export const onNewVersion = (handler: (p: NewVersionPayload) => void): Promise<UnlistenFn> =>
  listen<NewVersionPayload>("library://new-version", (e) => handler(e.payload));

export const onNewProject = (handler: (p: NewProjectPayload) => void): Promise<UnlistenFn> =>
  listen<NewProjectPayload>("library://new-project", (e) => handler(e.payload));

export const onWatcherError = (handler: (p: { message: string }) => void): Promise<UnlistenFn> =>
  listen<{ message: string }>("watcher://error", (e) => handler(e.payload));

export const onThumbnailReady = (handler: (p: ThumbnailEvent) => void): Promise<UnlistenFn> =>
  listen<ThumbnailEvent>("thumbnails://ready", (e) => handler(e.payload));

/** Ab M9: Frontend rendert das Vorschaubild selbst. */
export const onThumbnailNeeded = (handler: (p: ThumbnailEvent) => void): Promise<UnlistenFn> =>
  listen<ThumbnailEvent>("thumbnails://needed", (e) => handler(e.payload));

export const onBackupProgress = (handler: (p: BackupProgress) => void): Promise<UnlistenFn> =>
  listen<BackupProgress>("backup://progress", (e) => handler(e.payload));

/** Nur automatische Sicherungen; von Hand gestartete melden sich über ihren Aufruf. */
export const onBackupFinished = (handler: (r: BackupReport) => void): Promise<UnlistenFn> =>
  listen<BackupReport>("backup://finished", (e) => handler(e.payload));

export const onBackupFailed = (handler: (e: AppError) => void): Promise<UnlistenFn> =>
  listen<AppError>("backup://failed", (e) => handler(e.payload));

/** Klick auf ein Projekt im Tray-Menü „Zuletzt hinzugefügt“. */
export const onTrayOpenProject = (handler: (p: { projectId: string }) => void): Promise<UnlistenFn> =>
  listen<{ projectId: string }>("tray://open-project", (e) => handler(e.payload));

export type FileDropEvent = { type: "enter" | "over"; paths?: string[] } | { type: "drop"; paths: string[] } | { type: "leave" };

/** Dateien aus Finder/Explorer werden über das Fenster gezogen bzw. losgelassen. */
export const onFileDrop = (handler: (e: FileDropEvent) => void): Promise<UnlistenFn> =>
  getCurrentWebview().onDragDropEvent((event) => {
    const p = event.payload;
    if (p.type === "drop") handler({ type: "drop", paths: p.paths });
    else if (p.type === "enter") handler({ type: "enter", paths: p.paths });
    else if (p.type === "over") handler({ type: "over" });
    else handler({ type: "leave" });
  });
