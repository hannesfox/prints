import { useMutation } from "@tanstack/react-query";
import * as api from "@/api/commands";
import { useImportStore } from "@/store/import";
import { useUiStore } from "@/store/ui";
import { t } from "@/i18n/de";
import { pickFolder } from "./usePickFolder";
import { useLibraryStatus } from "./useSettings";

/** Ordner wählen und eine Vorschau anzeigen. Gewechselt wird erst nach Bestätigung im Dialog. */
export function useChangeLibraryFolder() {
  const { data: status } = useLibraryStatus();
  const preview = useMutation({ mutationFn: api.previewLibrary });

  const run = async () => {
    const path = await pickFolder(t.onboarding.folderDialogTitle, status?.libraryPath ?? undefined);
    if (!path) return;
    preview.mutate(path, {
      onSuccess: (p) => {
        useUiStore.getState().setSettingsOpen(false);
        useImportStore.getState().openDialog(p);
      },
    });
  };

  return { run, isPending: preview.isPending, error: preview.error };
}
