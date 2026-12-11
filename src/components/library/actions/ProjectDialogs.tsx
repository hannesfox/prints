import { useActionStore } from "@/store/actions";
import { DeleteDialog } from "./DeleteDialog";
import { QuickLook } from "./QuickLook";
import { RenameDialog } from "./RenameDialog";
import { TagsDialog } from "./TagsDialog";

/** Einmal in der App eingehängt; geöffnet über `useActionStore.openDialog`. */
export function ProjectDialogs() {
  const { dialog, project, closeDialog } = useActionStore();
  if (!dialog || !project) return null;
  // key: Zustand (z. B. Eingabefeld) je Projekt neu beginnen.
  const key = `${dialog}-${project.id}`;
  switch (dialog) {
    case "rename":
      return <RenameDialog key={key} project={project} onClose={closeDialog} />;
    case "tags":
      return <TagsDialog key={key} project={project} onClose={closeDialog} />;
    case "delete":
      return <DeleteDialog key={key} project={project} onClose={closeDialog} />;
    case "quickLook":
      return <QuickLook key={key} project={project} onClose={closeDialog} />;
  }
}
