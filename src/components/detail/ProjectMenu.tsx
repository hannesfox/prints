import { Ellipsis, FolderOpen, Pencil, Tags, Trash2 } from "lucide-react";
import type { ProjectDetail } from "@/api/types";
import { Button } from "@/components/ui/button";
import {
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuItem,
  DropdownMenuSeparator,
  DropdownMenuTrigger,
} from "@/components/ui/dropdown-menu";
import { useReveal } from "@/hooks/useSlicers";
import { fileManagerName } from "@/lib/platform";
import { useActionStore } from "@/store/actions";
import { t } from "@/i18n/de";

/** „⋯“ in der Kopfzeile der Detailansicht. */
export function ProjectMenu({ project }: { project: ProjectDetail }) {
  const openDialog = useActionStore((s) => s.openDialog);
  const reveal = useReveal();
  const ref = { id: project.id, name: project.name };
  return (
    <DropdownMenu>
      <DropdownMenuTrigger asChild>
        <Button variant="ghost" size="icon-sm" aria-label={t.project.more}>
          <Ellipsis />
        </Button>
      </DropdownMenuTrigger>
      <DropdownMenuContent align="start" className="w-56">
        <DropdownMenuItem onSelect={() => openDialog("rename", ref)}>
          <Pencil />
          {t.project.rename}
        </DropdownMenuItem>
        <DropdownMenuItem onSelect={() => openDialog("tags", ref)}>
          <Tags />
          {t.project.tags}
        </DropdownMenuItem>
        <DropdownMenuItem onSelect={() => reveal.mutate({ projectId: project.id })}>
          <FolderOpen />
          {t.slicer.reveal(fileManagerName)}
        </DropdownMenuItem>
        <DropdownMenuSeparator />
        <DropdownMenuItem variant="destructive" onSelect={() => openDialog("delete", ref)}>
          <Trash2 />
          {t.project.delete}
        </DropdownMenuItem>
      </DropdownMenuContent>
    </DropdownMenu>
  );
}
