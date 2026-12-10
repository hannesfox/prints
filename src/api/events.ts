// Typisierte Event-Listener (Backend → Frontend).
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import type { ImportProgress, ImportReport } from "./types";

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
