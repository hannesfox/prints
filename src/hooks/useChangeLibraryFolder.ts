import { toast } from "sonner";
import { t } from "@/i18n/de";
import { pickFolder } from "./usePickFolder";
import { useLibraryStatus, useSetLibraryPath } from "./useSettings";

/** Ordner-Dialog öffnen und die gewählte Bibliothek öffnen. */
export function useChangeLibraryFolder() {
  const setPath = useSetLibraryPath();
  const { data: status } = useLibraryStatus();

  const run = async () => {
    const path = await pickFolder(t.onboarding.folderDialogTitle, status?.libraryPath ?? undefined);
    if (!path) return;
    setPath.mutate(
      { path },
      { onSuccess: () => toast.success(t.settings.folderChanged) },
    );
  };

  return { run, isPending: setPath.isPending, error: setPath.error };
}
