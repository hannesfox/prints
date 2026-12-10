import { ChevronDown, FolderOpen } from "lucide-react";
import type { FileInfo } from "@/api/types";
import { Button } from "@/components/ui/button";
import {
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuItem,
  DropdownMenuLabel,
  DropdownMenuSeparator,
  DropdownMenuTrigger,
} from "@/components/ui/dropdown-menu";
import { useDefaultSlicer, useOpenInSlicer, useReveal } from "@/hooks/useSlicers";
import { fileManagerName } from "@/lib/platform";
import { useUiStore } from "@/store/ui";
import { t } from "@/i18n/de";

/** „In Bambu Studio öffnen ▾“ + „Im Finder zeigen“ */
export function SlicerActions({ projectId, file }: { projectId: string; file: FileInfo | null }) {
  const { slicers, preferred } = useDefaultSlicer(file?.kind ?? null);
  const openIn = useOpenInSlicer();
  const reveal = useReveal();
  const others = slicers.filter((s) => s.id !== preferred?.id);
  const canOpen = !!file && !file.missing && !!preferred;

  return (
    <div className="space-y-2 border-b px-4 py-3">
      <div className="flex">
        <Button
          className="min-w-0 flex-1 rounded-r-none"
          disabled={!canOpen || openIn.isPending}
          onClick={() => file && preferred && openIn.mutate({ fileId: file.id, slicer: preferred })}
        >
          <span className="truncate">{preferred ? t.slicer.openIn(preferred.name) : t.slicer.noSlicer}</span>
        </Button>
        <DropdownMenu>
          <DropdownMenuTrigger asChild>
            <Button className="rounded-l-none border-l border-primary-foreground/20 px-2" aria-label={t.slicer.otherSlicers}>
              <ChevronDown />
            </Button>
          </DropdownMenuTrigger>
          <DropdownMenuContent align="end">
            {others.length > 0 && <DropdownMenuLabel>{t.slicer.otherSlicers}</DropdownMenuLabel>}
            {others.map((s) => (
              <DropdownMenuItem
                key={s.id}
                disabled={!file || file.missing}
                onSelect={() => file && openIn.mutate({ fileId: file.id, slicer: s })}
              >
                {t.slicer.openIn(s.name)}
              </DropdownMenuItem>
            ))}
            {others.length > 0 && <DropdownMenuSeparator />}
            <DropdownMenuItem onSelect={() => useUiStore.getState().setSettingsOpen(true)}>
              {t.slicer.configure}
            </DropdownMenuItem>
          </DropdownMenuContent>
        </DropdownMenu>
      </div>
      <Button
        variant="secondary"
        className="w-full"
        onClick={() => reveal.mutate(file && !file.missing ? { fileId: file.id } : { projectId })}
      >
        <FolderOpen />
        {t.slicer.reveal(fileManagerName)}
      </Button>
    </div>
  );
}
