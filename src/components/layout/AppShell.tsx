import { PanelLeftOpen } from "lucide-react";
import { Button } from "@/components/ui/button";
import { EmptyLibrary } from "@/components/library/EmptyLibrary";
import { GroupToggle } from "@/components/library/GroupToggle";
import { LibraryGrid } from "@/components/library/LibraryGrid";
import { ZoomSlider } from "@/components/library/ZoomSlider";
import { ImportDialog } from "@/components/onboarding/ImportDialog";
import { LibraryOpenError } from "@/components/library/LibraryOpenError";
import { SettingsDialog } from "@/components/settings/SettingsDialog";
import { useLibraryStatus } from "@/hooks/useSettings";
import { isMac } from "@/lib/platform";
import { cn } from "@/lib/utils";
import { useUiStore } from "@/store/ui";
import { t } from "@/i18n/de";
import { lazy, Suspense } from "react";
import { useDetailStore } from "@/store/detail";
import { Sidebar } from "./Sidebar";

// three.js nur laden, wenn eine Detailansicht geöffnet wird.
const DetailView = lazy(() => import("@/components/detail/DetailView").then((m) => ({ default: m.DetailView })));

const FILTER_TITLES = {
  all: t.sidebar.all,
  favorites: t.sidebar.favorites,
  recent: t.sidebar.recent,
} as const;

export function AppShell() {
  const { sidebarCollapsed, toggleSidebar, filter } = useUiStore();
  const { data: status } = useLibraryStatus();
  const detailOpen = useDetailStore((s) => s.projectId !== null);

  const hasProjects = !!status && !status.error && !!status.libraryId && status.projectCount > 0;
  let content = null;
  if (status?.error || (status && !status.libraryId)) {
    content = <LibraryOpenError message={status.error ?? t.library.openError} />;
  } else if (status && status.projectCount > 0) {
    content = <LibraryGrid />;
  } else if (status) {
    content = <EmptyLibrary folder={status.libraryPath ?? ""} />;
  }

  return (
    <div className="flex h-full">
      {!sidebarCollapsed && <Sidebar />}
      <main className="relative flex min-w-0 flex-1 flex-col">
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
          {hasProjects && (
            <div className="ml-auto flex items-center gap-4">
              <GroupToggle />
              <ZoomSlider />
            </div>
          )}
        </header>
        <div className="min-h-0 flex-1 overflow-hidden">{content}</div>
        {/* Raster bleibt darunter erhalten (Scrollposition) */}
        {detailOpen && (
          <div className="absolute inset-0 z-20 flex bg-background">
            <Suspense fallback={null}>
              <DetailView />
            </Suspense>
          </div>
        )}
      </main>
      <SettingsDialog />
      <ImportDialog />
    </div>
  );
}
