// Typisierte Event-Listener (Backend → Frontend). Wird ab M3/M4 befüllt.
import { listen, type UnlistenFn } from "@tauri-apps/api/event";

export interface LibraryChangedPayload {
  projectIds: string[];
}

export const onLibraryChanged = (
  handler: (payload: LibraryChangedPayload) => void,
): Promise<UnlistenFn> =>
  listen<LibraryChangedPayload>("library://changed", (e) => handler(e.payload));
