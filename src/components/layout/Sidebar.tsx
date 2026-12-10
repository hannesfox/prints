import type { ReactNode } from "react";
import { Clock, Heart, LayoutGrid, Moon, PanelLeftClose, Settings, Sun } from "lucide-react";
import { Button } from "@/components/ui/button";
import { Tooltip, TooltipContent, TooltipTrigger } from "@/components/ui/tooltip";
import { useResolvedTheme } from "@/hooks/useTheme";
import { useUpdateSettings } from "@/hooks/useSettings";
import { isMac } from "@/lib/platform";
import { cn } from "@/lib/utils";
import type { FileKind } from "@/api/types";
import { type LibraryFilter, useUiStore } from "@/store/ui";
import { t } from "@/i18n/de";
import { SidebarTags } from "./SidebarTags";

const NAV: { id: LibraryFilter; label: string; icon: ReactNode }[] = [
  { id: "all", label: t.sidebar.all, icon: <LayoutGrid /> },
  { id: "favorites", label: t.sidebar.favorites, icon: <Heart /> },
  { id: "recent", label: t.sidebar.recent, icon: <Clock /> },
];

const FILE_TYPES: { id: FileKind; label: string }[] = [
  { id: "3mf", label: "3MF" },
  { id: "stl", label: "STL" },
  { id: "step", label: "STEP" },
];

function SectionTitle({ children }: { children: ReactNode }) {
  return (
    <h2 className="px-2 pt-4 pb-1 text-[11px] font-semibold tracking-wide text-muted-foreground uppercase">
      {children}
    </h2>
  );
}

export function Sidebar() {
  const { filter, setFilter, kinds, toggleKind, toggleSidebar, setSettingsOpen } = useUiStore();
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

      <nav className="flex-1 overflow-y-auto px-2" aria-label={t.sidebar.library}>
        <SectionTitle>{t.sidebar.library}</SectionTitle>
        {NAV.map((item) => (
          <button
            key={item.id}
            type="button"
            onClick={() => setFilter(item.id)}
            aria-current={filter === item.id ? "page" : undefined}
            className={cn(
              "flex w-full items-center gap-2 rounded-md px-2 py-1.5 text-sm transition-colors duration-150 [&_svg]:size-4",
              filter === item.id
                ? "bg-sidebar-accent font-medium text-sidebar-accent-foreground [&_svg]:text-primary"
                : "hover:bg-sidebar-accent/60",
            )}
          >
            {item.icon}
            {item.label}
          </button>
        ))}

        <SectionTitle>{t.sidebar.fileTypes}</SectionTitle>
        <div className="flex gap-1.5 px-2">
          {FILE_TYPES.map((type) => {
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
