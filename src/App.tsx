import { FirstRunWizard } from "@/components/onboarding/FirstRunWizard";
import { AppShell } from "@/components/layout/AppShell";
import { useSettings } from "@/hooks/useSettings";
import { useApplyTheme } from "@/hooks/useTheme";
import { useBackendEvents } from "@/hooks/useBackendEvents";
import { useThumbnailRenderer } from "@/hooks/useThumbnailRenderer";
import { useLibraryStatus } from "@/hooks/useSettings";

export default function App() {
  useApplyTheme();
  useBackendEvents();
  const { data: settings, isPending } = useSettings();
  const { data: status } = useLibraryStatus();
  useThumbnailRenderer(settings?.onboardingCompleted ? status?.libraryId : null);

  if (isPending || !settings) return null;
  if (!settings.onboardingCompleted || !settings.libraryPath) return <FirstRunWizard />;
  return <AppShell />;
}
