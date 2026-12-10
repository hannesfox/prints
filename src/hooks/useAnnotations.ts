import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { toast } from "sonner";
import * as api from "@/api/commands";
import type { ProjectDetail } from "@/api/types";
import { errorMessage } from "@/lib/errors";

export const useFacets = () => useQuery({ queryKey: ["facets"], queryFn: api.listFacets });

function useInvalidate() {
  const qc = useQueryClient();
  return () => {
    for (const key of ["project", "projects", "facets"]) void qc.invalidateQueries({ queryKey: [key] });
  };
}

/** Favorit umschalten (optimistisch in der Detailansicht). */
export function useSetFavorite() {
  const qc = useQueryClient();
  const invalidate = useInvalidate();
  return useMutation({
    mutationFn: ({ id, favorite }: { id: string; favorite: boolean }) => api.setFavorite(id, favorite),
    onMutate: ({ id, favorite }) => {
      qc.setQueryData<ProjectDetail>(["project", id], (p) => (p ? { ...p, favorite } : p));
    },
    onError: (e) => toast.error(errorMessage(e)),
    onSettled: invalidate,
  });
}

export function useSetTags() {
  const qc = useQueryClient();
  const invalidate = useInvalidate();
  return useMutation({
    mutationFn: ({ id, tags }: { id: string; tags: string[] }) => api.setTags(id, tags),
    onMutate: ({ id, tags }) => {
      qc.setQueryData<ProjectDetail>(["project", id], (p) => (p ? { ...p, tags } : p));
    },
    onError: (e) => toast.error(errorMessage(e)),
    onSettled: invalidate,
  });
}

export function useSetNotes() {
  const qc = useQueryClient();
  return useMutation({
    mutationFn: ({ id, text }: { id: string; text: string }) => api.setNotes(id, text),
    onSuccess: (_, { id, text }) =>
      qc.setQueryData<ProjectDetail>(["project", id], (p) => (p ? { ...p, notes: text } : p)),
    onError: (e) => toast.error(errorMessage(e)),
  });
}
