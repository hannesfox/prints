import { useMutation } from "@tanstack/react-query";
import * as api from "@/api/commands";
import type { ImportOptions } from "@/api/types";
import { useImportStore } from "@/store/import";

export function useStartImport() {
  return useMutation({
    mutationFn: (options: ImportOptions) => api.startImport(options),
    onMutate: () => useImportStore.getState().started(),
    onError: () => useImportStore.getState().reset(),
  });
}

export function useRescanLibrary() {
  return useMutation({
    mutationFn: api.rescanLibrary,
    onMutate: () => useImportStore.getState().started(),
    onError: () => useImportStore.getState().reset(),
  });
}
