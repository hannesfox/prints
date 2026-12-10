import { FirstRunWizard } from "@/components/onboarding/FirstRunWizard";
import { AppShell } from "@/components/layout/AppShell";
import { useSettings } from "@/hooks/useSettings";
import { useApplyTheme } from "@/hooks/useTheme";
import { useBackendEvents } from "@/hooks/useBackendEvents";

export default function App() {
  useApplyTheme();
  useBackendEvents();
  const { data: settings, isPending } = useSettings();

  if (isPending || !settings) return null;
  if (!settings.onboardingCompleted || !settings.libraryPath) return <FirstRunWizard />;
  return <AppShell />;
}
