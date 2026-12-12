import { useEffect } from "react";
import { toast } from "sonner";
import { useUpdaterStore } from "@/store/updater";
import { useUiStore } from "@/store/ui";
import { t } from "@/i18n/de";

/** Kurz nach dem Start einmal still nach Updates suchen. */
const STARTUP_DELAY_MS = 5_000;

/** Sucht nach dem Start im Hintergrund nach einem Update und bietet es per Toast an. */
export function useUpdateCheckOnStart() {
  useEffect(() => {
    // In `pnpm tauri dev` nicht nach Updates suchen – die Dev-Version ist kein Release.
    if (import.meta.env.DEV) return;
    const timer = window.setTimeout(async () => {
      const update = await useUpdaterStore.getState().check();
      // Ohne Internet o. Ä. kein Fehler-Toast beim Start; der Status steht in den Einstellungen.
      if (!update) return;
      toast.info(t.updater.toast(update.version), {
        id: "update-available",
        description: t.updater.toastHint,
        duration: Infinity,
        action: {
          label: t.updater.installShort,
          onClick: () => {
            useUiStore.getState().setSettingsOpen(true);
            void useUpdaterStore.getState().install();
          },
        },
        cancel: { label: t.updater.later, onClick: () => {} },
      });
    }, STARTUP_DELAY_MS);
    return () => window.clearTimeout(timer);
  }, []);
}
