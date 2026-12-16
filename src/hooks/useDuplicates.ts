import { useQuery } from "@tanstack/react-query";
import * as api from "@/api/commands";

export function useDuplicates(enabled: boolean) {
  return useQuery({ queryKey: ["duplicates"], queryFn: api.findDuplicates, enabled });
}

/** Vorschaubild einer Version (Pfad → URL fürs Asset-Protokoll). */
export function useVersionThumbnail(versionId: string) {
  return useQuery({
    queryKey: ["thumbnail", versionId],
    queryFn: async () => {
      const path = await api.getThumbnailPath(versionId);
      return path ? api.thumbnailUrl(path) : null;
    },
  });
}
