import { PanelLeftOpen } from "lucide-react";
import { Button } from "@/components/ui/button";
import { EmptyLibrary } from "@/components/library/EmptyLibrary";
import { LibraryPlaceholder } from "@/components/library/LibraryPlaceholder";
import { ImportDialog } from "@/components/onboarding/ImportDialog";
import { LibraryOpenError } from "@/components/library/LibraryOpenError";
import { SettingsDialog } from "@/components/settings/SettingsDialog";
import { useLibraryStatus } from "@/hooks/useSettings";
import { isMac } from "@/lib/platform";
import { cn } from "@/lib/utils";
import { useUiStore } from "@/store/ui";
import { t } from "@/i18n/de";
import { Sidebar } from "./Sidebar";

const FILTER_TITLES = {
  all: t.sidebar.all,
  favorites: t.sidebar.favorites,
  recent: t.sidebar.recent,
} as const;

export function AppShell() {
  const { sidebarCollapsed, toggleSidebar, filter } = useUiStore();
  const { data: status } = useLibraryStatus();

  let content = null;
  if (status?.error || (status && !status.libraryId)) {
    content = <LibraryOpenError message={status.error ?? t.library.openError} />;
  } else if (status && status.projectCount > 0) {
    content = <LibraryPlaceholder count={status.projectCount} />;
  } else if (status) {
    content = <EmptyLibrary folder={status.libraryPath ?? ""} />;
  }

  return (
    <div className="flex h-full">
      {!sidebarCollapsed && <Sidebar />}
      <main className="flex min-w-0 flex-1 flex-col">
        <header
          data-tauri-drag-region
          className={cn(
            "flex h-12 shrink-0 items-center gap-2 border-b px-4",
            sidebarCollapsed && isMac && "pl-20",
          )}
        >
          {sidebarCollapsed && (
            <Button variant="ghost" size="icon-sm" aria-label={t.sidebar.expand} onClick={toggleSidebar}>
              <PanelLeftOpen />
            </Button>
          )}
          <h1 data-tauri-drag-region className="text-sm font-semibold">
            {FILTER_TITLES[filter]}
          </h1>
        </header>
        <div className="min-h-0 flex-1 overflow-auto">{content}</div>
      </main>
      <SettingsDialog />
      <ImportDialog />
    </div>
  );
}
