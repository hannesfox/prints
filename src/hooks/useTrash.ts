import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { toast } from "sonner";
import * as api from "@/api/commands";
import { errorMessage } from "@/lib/errors";
import { t } from "@/i18n";

export const useTrash = () => useQuery({ queryKey: ["trash"], queryFn: api.listTrash });

function useRefresh() {
  const qc = useQueryClient();
  return () => {
    for (const key of ["trash", "projects", "project", "facets", "libraryStatus", "storage", "ignored", "statistics"]) {
      void qc.invalidateQueries({ queryKey: [key] });
    }
  };
}

export function useRestoreProject() {
  const refresh = useRefresh();
  return useMutation({
    mutationFn: ({ id }: { id: string; name: string }) => api.restoreProject(id),
    onSuccess: (_, { name }) => toast.success(t.trash.restored(name)),
    onError: (e) => toast.error(errorMessage(e)),
    onSettled: refresh,
  });
}

/** Ein Projekt endgültig löschen, ohne ID alle. */
export function usePurge() {
  const refresh = useRefresh();
  return useMutation({
    mutationFn: async (id: string | null) => {
      if (id) await api.purgeProject(id);
      else await api.emptyTrash();
    },
    onError: (e) => toast.error(errorMessage(e)),
    onSettled: refresh,
  });
}
