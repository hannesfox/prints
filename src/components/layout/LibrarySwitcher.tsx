import { ChevronsUpDown, Library, Plus } from "lucide-react";
import {
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuItem,
  DropdownMenuRadioGroup,
  DropdownMenuRadioItem,
  DropdownMenuSeparator,
  DropdownMenuTrigger,
} from "@/components/ui/dropdown-menu";
import { useChangeLibraryFolder } from "@/hooks/useChangeLibraryFolder";
import { useSwitchLibrary } from "@/hooks/useLibraries";
import { useSettings } from "@/hooks/useSettings";
import { useImportStore } from "@/store/import";
import { t } from "@/i18n";

/** Geöffnete Bibliothek anzeigen und umschalten (privat, Firma …). */
export function LibrarySwitcher() {
  const { data: settings } = useSettings();
  const switchTo = useSwitchLibrary();
  const add = useChangeLibraryFolder();
  const importing = useImportStore((s) => s.phase === "running");
  const libraries = settings?.libraries ?? [];
  const current = libraries.find((l) => l.path === settings?.libraryPath);
  if (!current) return null;
  return (
    <DropdownMenu>
      <DropdownMenuTrigger
        disabled={switchTo.isPending || importing}
        aria-label={`${t.libraries.title}: ${current.name}`}
        className="mx-2 flex items-center gap-2 rounded-md border bg-background/50 px-2 py-1.5 text-sm font-medium transition-colors duration-150 hover:bg-sidebar-accent/60 disabled:opacity-60"
      >
        <Library className="size-4 shrink-0 text-primary" aria-hidden />
        <span className="min-w-0 flex-1 truncate text-left">{current.name}</span>
        <ChevronsUpDown className="size-3.5 shrink-0 text-muted-foreground" aria-hidden />
      </DropdownMenuTrigger>
      <DropdownMenuContent align="start" className="w-64">
        <DropdownMenuRadioGroup
          value={current.path}
          onValueChange={(path) => path !== current.path && switchTo.mutate(path)}
        >
          {libraries.map((l) => (
            <DropdownMenuRadioItem key={l.path} value={l.path} title={l.path}>
              <span className="min-w-0">
                <span className="block truncate">{l.name}</span>
                <span className="block truncate text-xs text-muted-foreground">{l.path}</span>
              </span>
            </DropdownMenuRadioItem>
          ))}
        </DropdownMenuRadioGroup>
        <DropdownMenuSeparator />
        <DropdownMenuItem onSelect={() => void add.run()}>
          <Plus />
          {t.libraries.add}
        </DropdownMenuItem>
      </DropdownMenuContent>
    </DropdownMenu>
  );
}
