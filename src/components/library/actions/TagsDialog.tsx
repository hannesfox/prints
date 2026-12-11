import { Dialog, DialogContent, DialogHeader, DialogTitle } from "@/components/ui/dialog";
import { TagEditor } from "@/components/detail/TagEditor";
import { useProject } from "@/hooks/useDetail";
import type { ProjectRef } from "@/store/actions";
import { t } from "@/i18n/de";

export function TagsDialog({ project, onClose }: { project: ProjectRef; onClose: () => void }) {
  const { data } = useProject(project.id);
  return (
    <Dialog open onOpenChange={(o) => !o && onClose()}>
      <DialogContent className="sm:max-w-md">
        <DialogHeader>
          <DialogTitle>{t.project.tagsTitle(project.name)}</DialogTitle>
        </DialogHeader>
        {data && <TagEditor projectId={project.id} tags={data.tags} />}
      </DialogContent>
    </Dialog>
  );
}
