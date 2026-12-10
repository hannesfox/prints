import { useEffect, useMemo } from "react";
import { useInfiniteQuery } from "@tanstack/react-query";
import * as api from "@/api/commands";
import type { ProjectQuery, ProjectSort } from "@/api/types";
import { useUiStore } from "@/store/ui";

const PAGE_SIZE = 500;

/** Aktuelle Abfrage aus Seitenleiste und Gruppierung. */
export function useProjectQuery(): Omit<ProjectQuery, "cursor" | "limit"> {
  const { filter, kinds, groupBy } = useUiStore();
  const sort: ProjectSort = filter === "recent" || groupBy === "updated" ? "updatedDesc" : "createdDesc";
  return useMemo(
    () => ({ sort, favoritesOnly: filter === "favorites", kinds: [...kinds].sort() }),
    [sort, filter, kinds],
  );
}

/** Lädt alle Seiten nacheinander (das Raster braucht die vollständige Gruppierung). */
export function useProjects(query: Omit<ProjectQuery, "cursor" | "limit">) {
  const q = useInfiniteQuery({
    queryKey: ["projects", query],
    queryFn: ({ pageParam }) => api.listProjects({ ...query, cursor: pageParam, limit: PAGE_SIZE }),
    initialPageParam: null as string | null,
    getNextPageParam: (last) => last.nextCursor,
  });
  const { hasNextPage, isFetchingNextPage, fetchNextPage } = q;

  useEffect(() => {
    if (hasNextPage && !isFetchingNextPage) void fetchNextPage();
  }, [hasNextPage, isFetchingNextPage, fetchNextPage]);

  const items = useMemo(() => q.data?.pages.flatMap((p) => p.items) ?? [], [q.data]);
  return { items, total: q.data?.pages[0]?.total ?? 0, isLoading: q.isLoading, error: q.error };
}
