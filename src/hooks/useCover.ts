import { useMutation, useQueryClient } from "@tanstack/react-query";
import { toast } from "sonner";
import * as api from "@/api/commands";
import { prepareCoverImage } from "@/lib/coverImage";
import { errorMessage } from "@/lib/errors";
import { t } from "@/i18n";

/** Titelbild: eine Datei des Projekts, `null` = automatisch oder ein eigenes Bild. */
export function useSetCover(projectId: string) {
  const qc = useQueryClient();
  return useMutation({
    mutationFn: async (cover: { fileId: string | null } | { image: File }) => {
      if (!("image" in cover)) return api.setCoverFile(projectId, cover.fileId);
      const bytes = await prepareCoverImage(cover.image).catch(() => {
        throw new Error(t.cover.invalid);
      });
      return api.setCoverImage(projectId, bytes);
    },
    onError: (e) => toast.error(errorMessage(e)),
    onSettled: () => {
      for (const key of ["project", "projects"]) void qc.invalidateQueries({ queryKey: [key] });
    },
  });
}
