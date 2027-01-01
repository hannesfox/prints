import { useMutation } from "@tanstack/react-query";
import { toast } from "sonner";
import * as api from "@/api/commands";
import { errorMessage } from "@/lib/errors";
import { useImportStore } from "@/store/import";
import { useUiStore } from "@/store/ui";
import { t } from "@/i18n";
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
      onError: (e) => toast.error(errorMessage(e)),
      onSuccess: (p) => {
        useUiStore.getState().setSettingsOpen(false);
        useImportStore.getState().openDialog(p);
      },
    });
  };

  return { run, isPending: preview.isPending, error: preview.error };
}
