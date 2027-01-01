import { PanelLeftOpen } from "lucide-react";
import { Button } from "@/components/ui/button";
import { EmptyLibrary } from "@/components/library/EmptyLibrary";
import { GroupToggle } from "@/components/library/GroupToggle";
import { LibraryGrid } from "@/components/library/LibraryGrid";
import { ZoomSlider } from "@/components/library/ZoomSlider";
import { FilterBar } from "@/components/search/FilterBar";
import { SearchBar } from "@/components/search/SearchBar";
import { SortMenu } from "@/components/search/SortMenu";
import { ImportDialog } from "@/components/onboarding/ImportDialog";
import { LibraryOpenError } from "@/components/library/LibraryOpenError";
import { SettingsDialog } from "@/components/settings/SettingsDialog";
import { CrashNotice } from "@/components/error/CrashNotice";
import { ErrorBoundary } from "@/components/error/ErrorBoundary";
import { ProjectDialogs } from "@/components/library/actions/ProjectDialogs";
import { useLibraryStatus } from "@/hooks/useSettings";
import { DuplicatesView } from "@/components/duplicates/DuplicatesView";
import { StatisticsView } from "@/components/stats/StatisticsView";
import { TrashView } from "@/components/trash/TrashView";
import { DropOverlay } from "@/components/library/DropOverlay";
import { useFileDrop } from "@/hooks/useFileDrop";
import { useActiveAlbum } from "@/hooks/useSmartAlbums";
import { useProject } from "@/hooks/useDetail";
import { useUpdateCheckOnStart } from "@/hooks/useUpdateCheck";
import { isMac } from "@/lib/platform";
import { cn } from "@/lib/utils";
import { useUiStore } from "@/store/ui";
import { t } from "@/i18n";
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

const VIEW_TITLES = {
  duplicates: t.duplicates.title,
  statistics: t.stats.title,
  trash: t.trash.title,
} as const;

export function AppShell() {
  const { sidebarCollapsed, toggleSidebar, filter, view } = useUiStore();
  const { data: status } = useLibraryStatus();
  const detailProjectId = useDetailStore((s) => s.projectId);
  const detailOpen = detailProjectId !== null;
  const { data: detailProject } = useProject(detailProjectId);
  const activeAlbum = useActiveAlbum();
  useUpdateCheckOnStart();

  const libraryOpen = !!status && !status.error && !!status.libraryId;
  const dragging = useFileDrop(libraryOpen);
  const inLibrary = view === "library";
  const hasProjects = libraryOpen && status.projectCount > 0;
  const title = view === "library" ? (activeAlbum?.name ?? FILTER_TITLES[filter]) : VIEW_TITLES[view];
  let content = null;
  if (status?.error || (status && !status.libraryId)) {
    content = <LibraryOpenError message={status.error ?? t.library.openError} />;
  } else if (view === "duplicates") {
    content = <DuplicatesView />;
  } else if (view === "statistics") {
    content = <StatisticsView />;
  } else if (view === "trash") {
    content = <TrashView />;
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
          <h1 data-tauri-drag-region className="shrink-0 text-sm font-semibold">
            {title}
          </h1>
          {hasProjects && inLibrary && (
            <>
              <div data-tauri-drag-region className="flex flex-1 justify-center px-4">
                <SearchBar />
              </div>
              <div className="flex shrink-0 items-center gap-3">
                <SortMenu />
                <GroupToggle />
                <ZoomSlider />
              </div>
            </>
          )}
        </header>
        {hasProjects && inLibrary && <FilterBar />}
        <div className="min-h-0 flex-1 overflow-hidden">
          <ErrorBoundary
            area="Bibliothek"
            resetKey={`${view}/${filter}`}
            fallback={(retry) => (
              <CrashNotice title={t.crash.title} text={t.crash.text} actionLabel={t.updater.retry} onAction={retry} />
            )}
          >
            {content}
          </ErrorBoundary>
        </div>
        {/* Raster bleibt darunter erhalten (Scrollposition) */}
        {detailOpen && (
          <div className="absolute inset-0 z-20 flex bg-background">
            <ErrorBoundary
              area="Detailansicht"
              resetKey={detailProjectId}
              fallback={(retry) => (
                <CrashNotice
                  title={t.crash.title}
                  text={t.crash.text}
                  actionLabel={t.updater.retry}
                  onAction={retry}
                  onBack={() => useDetailStore.getState().close()}
                />
              )}
            >
              <Suspense fallback={null}>
                <DetailView />
              </Suspense>
            </ErrorBoundary>
          </div>
        )}
        {dragging && <DropOverlay projectName={detailOpen ? (detailProject?.name ?? null) : null} />}
      </main>
      <SettingsDialog />
      <ProjectDialogs />
      <ImportDialog />
    </div>
  );
}
