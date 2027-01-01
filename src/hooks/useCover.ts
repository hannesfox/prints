import { useMutation, useQueryClient } from "@tanstack/react-query";
import { toast } from "sonner";
import * as api from "@/api/commands";
import { prepareCoverImage } from "@/lib/coverImage";
import { errorMessage } from "@/lib/errors";
import { squareImage } from "@/three/captureView";
import { t } from "@/i18n";

/** Titelbild: eine Datei des Projekts, `null` = automatisch ein eigenes Bild oder die aktuelle 3D-Ansicht. */
export function useSetCover(projectId: string) {
  const qc = useQueryClient();
  return useMutation({
    mutationFn: async (cover: { fileId: string | null } | { image: File } | { view: HTMLCanvasElement }) => {
      if ("fileId" in cover) return api.setCoverFile(projectId, cover.fileId);
      const image = "view" in cover ? squareImage(cover.view) : Promise.resolve(cover.image);
      const bytes = await image.then(prepareCoverImage).catch(() => {
        throw new Error(t.cover.invalid);
      });
      return api.setCoverImage(projectId, bytes);
    },
    onSuccess: () => toast.success(t.cover.done),
    onError: (e) => toast.error(errorMessage(e)),
    onSettled: () => {
      for (const key of ["project", "projects"]) void qc.invalidateQueries({ queryKey: [key] });
    },
  });
}
