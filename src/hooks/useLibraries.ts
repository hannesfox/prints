import { useMutation, useQueryClient } from "@tanstack/react-query";
import { toast } from "sonner";
import * as api from "@/api/commands";
import { errorMessage } from "@/lib/errors";
import { useDetailStore } from "@/store/detail";
import { useImportStore } from "@/store/import";
import { useSearchStore } from "@/store/search";
import { useUiStore } from "@/store/ui";
import { useRescanLibrary } from "./useImport";
import { queryKeys, useSetLibraryPath } from "./useSettings";

/** Alles schließen, was sich auf die bisherige Bibliothek bezieht. */
export function leaveLibrary() {
  useDetailStore.getState().close();
  useSearchStore.getState().reset();
  useUiStore.setState({ kinds: [], filter: "all", view: "library", selectedId: null, hoverId: null });
}

/** Zu einer bekannten Bibliothek wechseln und sie neu einlesen. */
export function useSwitchLibrary() {
  const setPath = useSetLibraryPath();
  const rescan = useRescanLibrary();
  return useMutation({
    mutationFn: async (path: string) => {
      const preview = await api.previewLibrary(path);
      if (!preview.existingLibrary) {
        // Die Bibliotheksdaten fehlen dort → wie ein neuer Ordner erst nachfragen.
        useUiStore.getState().setSettingsOpen(false);
        useImportStore.getState().openDialog(preview);
        return;
      }
      leaveLibrary();
      await setPath.mutateAsync({ path });
      await rescan.mutateAsync();
    },
    onError: (e) => toast.error(errorMessage(e)),
  });
}

/** Umbenennen oder aus der Liste nehmen; am Ordner ändert sich nichts. */
export function useEditLibraries() {
  const qc = useQueryClient();
  return useMutation({
    mutationFn: (change: { path: string; name: string | null }) =>
      change.name === null ? api.forgetLibrary(change.path) : api.renameLibrary(change.path, change.name),
    onSuccess: (settings) => qc.setQueryData(queryKeys.settings, settings),
    onError: (e) => toast.error(errorMessage(e)),
  });
}
