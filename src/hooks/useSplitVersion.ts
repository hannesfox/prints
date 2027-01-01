import { useMutation, useQueryClient, type QueryClient } from "@tanstack/react-query";
import { toast } from "sonner";
import * as api from "@/api/commands";
import { errorMessage } from "@/lib/errors";
import { useDetailStore } from "@/store/detail";
import { t } from "@/i18n";

/** Falsch zugeordnete Version als eigenes Projekt ablegen (auch aus dem Hinweis heraus). */
export async function splitVersion(qc: QueryClient, versionId: string) {
  try {
    const p = await api.splitVersion(versionId);
    toast.success(t.split.done(p.name), {
      action: { label: t.project.open, onClick: () => useDetailStore.getState().open(p.projectId) },
    });
  } catch (e) {
    toast.error(errorMessage(e));
  }
  for (const key of ["project", "versions", "projects", "libraryStatus"]) void qc.invalidateQueries({ queryKey: [key] });
}

export function useSplitVersion() {
  const qc = useQueryClient();
  return useMutation({ mutationFn: (versionId: string) => splitVersion(qc, versionId) });
}
