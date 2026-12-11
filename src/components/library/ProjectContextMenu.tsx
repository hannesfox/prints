import type { ReactNode } from "react";
import { Eye, FolderOpen, Heart, HeartOff, Pencil, Printer, SquareArrowOutUpRight, Tags, Trash2 } from "lucide-react";
import type { ProjectSummary } from "@/api/types";
import {
  ContextMenu,
  ContextMenuContent,
  ContextMenuItem,
  ContextMenuSeparator,
  ContextMenuShortcut,
  ContextMenuTrigger,
} from "@/components/ui/context-menu";
import { useSetFavorite } from "@/hooks/useAnnotations";
import { useOpenProjectInSlicer } from "@/hooks/useProjectActions";
import { useReveal } from "@/hooks/useSlicers";
import { fileManagerName, isMac } from "@/lib/platform";
import { useActionStore } from "@/store/actions";
import { useDetailStore } from "@/store/detail";
import { t } from "@/i18n/de";

const mod = isMac ? "⌘" : "Strg+";

/** Rechtsklick-Menü einer Kachel (CLAUDE.md 13.2). */
export function ProjectContextMenu({ project, children }: { project: ProjectSummary; children: ReactNode }) {
  const openDialog = useActionStore((s) => s.openDialog);
  const openInSlicer = useOpenProjectInSlicer();
  const reveal = useReveal();
  const favorite = useSetFavorite();
  return (
    <ContextMenu>
      <ContextMenuTrigger asChild>{children}</ContextMenuTrigger>
      <ContextMenuContent>
        <ContextMenuItem onSelect={() => useDetailStore.getState().open(project.id)}>
          <SquareArrowOutUpRight />
          {t.project.open}
          <ContextMenuShortcut>↵</ContextMenuShortcut>
        </ContextMenuItem>
        <ContextMenuItem
          disabled={!project.coverVersionId}
          onSelect={() => openDialog("quickLook", project)}
        >
          <Eye />
          {t.project.quickLook}
          <ContextMenuShortcut>␣</ContextMenuShortcut>
        </ContextMenuItem>
        <ContextMenuItem disabled={project.fileCount === 0} onSelect={() => openInSlicer.mutate(project.id)}>
          <Printer />
          {t.slicer.openInShort}
          <ContextMenuShortcut>{mod}O</ContextMenuShortcut>
        </ContextMenuItem>
        <ContextMenuItem onSelect={() => reveal.mutate({ projectId: project.id })}>
          <FolderOpen />
          {t.slicer.reveal(fileManagerName)}
        </ContextMenuItem>
        <ContextMenuSeparator />
        <ContextMenuItem onSelect={() => favorite.mutate({ id: project.id, favorite: !project.favorite })}>
          {project.favorite ? <HeartOff /> : <Heart />}
          {project.favorite ? t.annotations.favoriteRemove : t.annotations.favoriteAdd}
        </ContextMenuItem>
        <ContextMenuItem onSelect={() => openDialog("rename", project)}>
          <Pencil />
          {t.project.rename}
        </ContextMenuItem>
        <ContextMenuItem onSelect={() => openDialog("tags", project)}>
          <Tags />
          {t.project.tags}
        </ContextMenuItem>
        <ContextMenuSeparator />
        <ContextMenuItem variant="destructive" onSelect={() => openDialog("delete", project)}>
          <Trash2 />
          {t.project.delete}
        </ContextMenuItem>
      </ContextMenuContent>
    </ContextMenu>
  );
}
