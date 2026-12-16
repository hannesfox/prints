import { useState } from "react";
import { Ellipsis, Pencil, Plus, RefreshCw, Sparkles, Trash2 } from "lucide-react";
import type { SmartAlbum } from "@/api/types";
import { ConfirmDialog } from "@/components/detail/ConfirmDialog";
import { Button } from "@/components/ui/button";
import {
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuItem,
  DropdownMenuSeparator,
  DropdownMenuTrigger,
} from "@/components/ui/dropdown-menu";
import { Tooltip, TooltipContent, TooltipTrigger } from "@/components/ui/tooltip";
import {
  applyAlbum,
  useActiveAlbum,
  useCreateSmartAlbum,
  useCurrentQuery,
  useDeleteSmartAlbum,
  useSmartAlbums,
  useUpdateSmartAlbum,
} from "@/hooks/useSmartAlbums";
import { isFiltering } from "@/lib/smartAlbum";
import { cn } from "@/lib/utils";
import { t } from "@/i18n";
import { SectionTitle } from "@/components/layout/SectionTitle";
import { AlbumNameDialog } from "./AlbumNameDialog";

type Dialog = { kind: "create" } | { kind: "rename"; album: SmartAlbum } | { kind: "delete"; album: SmartAlbum } | null;

/** Abschnitt „Intelligente Alben“ der Seitenleiste. */
export function SidebarAlbums() {
  const { data: albums = [] } = useSmartAlbums();
  const active = useActiveAlbum();
  const current = useCurrentQuery();
  const canSave = isFiltering(current);
  const [dialog, setDialog] = useState<Dialog>(null);
  const create = useCreateSmartAlbum();
  const update = useUpdateSmartAlbum();
  const remove = useDeleteSmartAlbum();

  return (
    <>
      <SectionTitle>
        <span className="flex items-center justify-between">
          {t.sidebar.smartAlbums}
          <Tooltip>
            <TooltipTrigger asChild>
              {/* span: Tooltip auch bei deaktiviertem Button */}
              <span>
                <Button
                  variant="ghost"
                  size="icon-sm"
                  className="size-5 [&_svg]:size-3.5"
                  aria-label={t.albums.add}
                  disabled={!canSave}
                  onClick={() => setDialog({ kind: "create" })}
                >
                  <Plus />
                </Button>
              </span>
            </TooltipTrigger>
            <TooltipContent>{canSave ? t.albums.saveCurrent : t.albums.noFilters}</TooltipContent>
          </Tooltip>
        </span>
      </SectionTitle>
      {albums.length === 0 ? (
        <p className="px-2 text-xs text-muted-foreground">{t.albums.empty}</p>
      ) : (
        <ul className="space-y-0.5">
          {albums.map((album) => {
            const on = active?.id === album.id;
            return (
              <li key={album.id} className="group relative">
                <button
                  type="button"
                  aria-current={on ? "page" : undefined}
                  onClick={() => applyAlbum(album)}
                  className={cn(
                    "flex w-full items-center gap-2 rounded-md px-2 py-1.5 pr-7 text-sm transition-colors duration-150 [&_svg]:size-4",
                    on
                      ? "bg-sidebar-accent font-medium text-sidebar-accent-foreground [&_svg]:text-primary"
                      : "hover:bg-sidebar-accent/60",
                  )}
                >
                  <Sparkles />
                  <span className="min-w-0 flex-1 truncate text-left">{album.name}</span>
                </button>
                <DropdownMenu>
                  <DropdownMenuTrigger asChild>
                    <Button
                      variant="ghost"
                      size="icon-sm"
                      aria-label={t.albums.actions(album.name)}
                      className="absolute top-1/2 right-0.5 size-6 -translate-y-1/2 opacity-0 group-hover:opacity-100 focus-visible:opacity-100 data-[state=open]:opacity-100"
                    >
                      <Ellipsis />
                    </Button>
                  </DropdownMenuTrigger>
                  <DropdownMenuContent align="start" className="w-64">
                    <DropdownMenuItem onSelect={() => setDialog({ kind: "rename", album })}>
                      <Pencil />
                      {t.albums.rename}
                    </DropdownMenuItem>
                    <DropdownMenuItem disabled={!canSave} onSelect={() => update.mutate({ album, query: current })}>
                      <RefreshCw />
                      {t.albums.updateQuery}
                    </DropdownMenuItem>
                    <DropdownMenuSeparator />
                    <DropdownMenuItem variant="destructive" onSelect={() => setDialog({ kind: "delete", album })}>
                      <Trash2 />
                      {t.albums.delete}
                    </DropdownMenuItem>
                  </DropdownMenuContent>
                </DropdownMenu>
              </li>
            );
          })}
        </ul>
      )}

      {dialog?.kind === "create" && (
        <AlbumNameDialog
          title={t.albums.createTitle}
          description={t.albums.createHint}
          initial=""
          submitLabel={t.albums.create}
          busy={create.isPending}
          onClose={() => setDialog(null)}
          onSubmit={(name) => create.mutate({ name, query: current }, { onSuccess: () => setDialog(null) })}
        />
      )}
      {dialog?.kind === "rename" && (
        <AlbumNameDialog
          title={t.albums.renameTitle}
          initial={dialog.album.name}
          submitLabel={t.albums.save}
          busy={update.isPending}
          onClose={() => setDialog(null)}
          onSubmit={(name) => update.mutate({ album: dialog.album, name }, { onSuccess: () => setDialog(null) })}
        />
      )}
      {dialog?.kind === "delete" && (
        <ConfirmDialog
          open
          onOpenChange={(o) => !o && setDialog(null)}
          title={t.albums.deleteTitle(dialog.album.name)}
          text={t.albums.deleteText}
          confirmLabel={t.albums.deleteConfirm}
          destructive
          onConfirm={() => remove.mutate(dialog.album)}
        />
      )}
    </>
  );
}
