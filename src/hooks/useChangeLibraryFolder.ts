import { toast } from "sonner";
import { useImportStore } from "@/store/import";
import { useUiStore } from "@/store/ui";
import { t } from "@/i18n/de";
import { pickFolder } from "./usePickFolder";
import { useLibraryStatus, useSetLibraryPath } from "./useSettings";

/** Ordner-Dialog öffnen, Bibliothek wechseln und ggf. den Import anbieten. */
export function useChangeLibraryFolder() {
  const setPath = useSetLibraryPath();
  const { data: status } = useLibraryStatus();

  const run = async () => {
    const path = await pickFolder(t.onboarding.folderDialogTitle, status?.libraryPath ?? undefined);
    if (!path) return;
    setPath.mutate(
      { path },
      {
        onSuccess: (preview) => {
          toast.success(t.settings.folderChanged);
          if (preview.fileCount > 0) {
            useUiStore.getState().setSettingsOpen(false);
            useImportStore.getState().openDialog(preview);
          }
        },
      },
    );
  };

  return { run, isPending: setPath.isPending, error: setPath.error };
}
