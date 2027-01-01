import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import * as api from "@/api/commands";
import type { SettingsPatch } from "@/api/types";

export const queryKeys = {
  settings: ["settings"] as const,
  libraryStatus: ["libraryStatus"] as const,
};

export function useSettings() {
  return useQuery({ queryKey: queryKeys.settings, queryFn: api.getSettings });
}

export function useUpdateSettings() {
  const qc = useQueryClient();
  return useMutation({
    mutationFn: (patch: SettingsPatch) => api.updateSettings(patch),
    onSuccess: (settings) => qc.setQueryData(queryKeys.settings, settings),
  });
}

export function useLibraryStatus() {
  return useQuery({
    queryKey: queryKeys.libraryStatus,
    queryFn: api.getLibraryStatus,
  });
}

export function useSetLibraryPath() {
  const qc = useQueryClient();
  return useMutation({
    mutationFn: ({
      path,
      createIfMissing = false,
    }: {
      path: string;
      createIfMissing?: boolean;
    }) => api.setLibraryPath(path, createIfMissing),
    onSuccess: async () => {
      // Daten der bisherigen Bibliothek nicht weiter anzeigen.
      const keep: string[] = [queryKeys.settings[0], queryKeys.libraryStatus[0]];
      await Promise.all(keep.map((k) => qc.invalidateQueries({ queryKey: [k] })));
      await qc.resetQueries({ predicate: (q) => !keep.includes(String(q.queryKey[0])) });
    },
  });
}
