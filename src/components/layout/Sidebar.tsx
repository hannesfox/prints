import type { ReactNode } from "react";
import { ChartColumn, Clock, Copy, Heart, LayoutGrid, Moon, PanelLeftClose, Settings, Sun, Trash2 } from "lucide-react";
import { Button } from "@/components/ui/button";
import { Tooltip, TooltipContent, TooltipTrigger } from "@/components/ui/tooltip";
import { useResolvedTheme } from "@/hooks/useTheme";
import { useUpdateSettings } from "@/hooks/useSettings";
import { isMac } from "@/lib/platform";
import { cn } from "@/lib/utils";
import { KINDS } from "@/lib/kinds";
import { type LibraryFilter, type MainView, useUiStore } from "@/store/ui";
import { useSearchStore } from "@/store/search";
import { t } from "@/i18n";
import { SidebarAlbums } from "@/components/albums/SidebarAlbums";
import { useActiveAlbum } from "@/hooks/useSmartAlbums";
import { LibrarySwitcher } from "./LibrarySwitcher";
import { SectionTitle } from "./SectionTitle";
import { SidebarTags } from "./SidebarTags";

const NAV: { id: LibraryFilter; label: string; icon: ReactNode }[] = [
  { id: "all", label: t.sidebar.all, icon: <LayoutGrid /> },
  { id: "favorites", label: t.sidebar.favorites, icon: <Heart /> },
  { id: "recent", label: t.sidebar.recent, icon: <Clock /> },
];

const VIEWS: { id: MainView; label: string; icon: ReactNode }[] = [
  { id: "duplicates", label: t.sidebar.duplicates, icon: <Copy /> },
  { id: "statistics", label: t.stats.title, icon: <ChartColumn /> },
  { id: "trash", label: t.trash.title, icon: <Trash2 /> },
];

export function Sidebar() {
  const { filter, setFilter, view, setView, kinds, setKinds, toggleKind, toggleSidebar, setSettingsOpen } = useUiStore();
  const activeAlbum = useActiveAlbum();
  const navItemClass = (on: boolean) =>
    cn(
      "flex w-full items-center gap-2 rounded-md px-2 py-1.5 text-sm transition-colors duration-150 [&_svg]:size-4",
      on ? "bg-sidebar-accent font-medium text-sidebar-accent-foreground [&_svg]:text-primary" : "hover:bg-sidebar-accent/60",
    );
  const resolved = useResolvedTheme();
  const updateSettings = useUpdateSettings();

  return (
    <aside className="flex w-56 shrink-0 flex-col border-r bg-sidebar text-sidebar-foreground">
      <div
        data-tauri-drag-region
        className={cn("flex h-12 shrink-0 items-center justify-end px-2", isMac && "pl-20")}
      >
        <Tooltip>
          <TooltipTrigger asChild>
            <Button variant="ghost" size="icon-sm" aria-label={t.sidebar.collapse} onClick={toggleSidebar}>
              <PanelLeftClose />
            </Button>
          </TooltipTrigger>
          <TooltipContent>{t.sidebar.collapse}</TooltipContent>
        </Tooltip>
      </div>

      <LibrarySwitcher />
      <nav className="flex-1 overflow-y-auto px-2" aria-label={t.sidebar.library}>
        <SectionTitle>{t.sidebar.library}</SectionTitle>
        {NAV.map((item) => {
          const on = view === "library" && !activeAlbum && filter === item.id;
          return (
            <button
              key={item.id}
              type="button"
              onClick={() => {
                // Aus einem Album zurück zu „Alle“ usw.: dessen Filter verlassen
                if (activeAlbum) {
                  useSearchStore.getState().reset();
                  setKinds([]);
                }
                setFilter(item.id);
              }}
              aria-current={on ? "page" : undefined}
              className={navItemClass(on)}
            >
              {item.icon}
              {item.label}
            </button>
          );
        })}
        {VIEWS.map((v) => (
          <button
            key={v.id}
            type="button"
            onClick={() => setView(v.id)}
            aria-current={view === v.id ? "page" : undefined}
            className={navItemClass(view === v.id)}
          >
            {v.icon}
            {v.label}
          </button>
        ))}

        <SidebarAlbums />

        <SectionTitle>{t.sidebar.fileTypes}</SectionTitle>
        <div className="flex flex-wrap gap-1.5 px-2">
          {KINDS.map((type) => {
            const on = kinds.includes(type.id);
            return (
              <button
                key={type.id}
                type="button"
                aria-pressed={on}
                aria-label={t.sidebar.filterKind(type.label)}
                onClick={() => toggleKind(type.id)}
                className={cn(
                  "rounded-md px-2 py-0.5 text-xs transition-colors duration-150",
                  on ? "bg-primary text-primary-foreground" : "bg-muted text-muted-foreground hover:text-foreground",
                )}
              >
                {type.label}
              </button>
            );
          })}
        </div>

        <SectionTitle>{t.sidebar.tags}</SectionTitle>
        <SidebarTags />
      </nav>

      <div className="flex items-center justify-between border-t p-2">
        <Button variant="ghost" size="sm" onClick={() => setSettingsOpen(true)}>
          <Settings />
          {t.sidebar.settings}
        </Button>
        <Tooltip>
          <TooltipTrigger asChild>
            <Button
              variant="ghost"
              size="icon-sm"
              aria-label={t.theme.toggle}
              onClick={() => updateSettings.mutate({ theme: resolved === "dark" ? "light" : "dark" })}
            >
              {resolved === "dark" ? <Sun /> : <Moon />}
            </Button>
          </TooltipTrigger>
          <TooltipContent>{t.theme.toggle}</TooltipContent>
        </Tooltip>
      </div>
    </aside>
  );
}
