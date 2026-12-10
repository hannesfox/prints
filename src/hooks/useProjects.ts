import { useEffect, useMemo } from "react";
import { useInfiniteQuery } from "@tanstack/react-query";
import * as api from "@/api/commands";
import type { DateField, FileKind, ProjectQuery, ProjectSort } from "@/api/types";
import { dayRange, intersect, presetRange } from "@/lib/dateRange";
import { parseSearch } from "@/lib/searchSyntax";
import { useSearchStore } from "@/store/search";
import { useUiStore } from "@/store/ui";
import { useDebounced } from "./useDebounced";

const PAGE_SIZE = 500;
const SEARCH_DEBOUNCE = 150;

const union = <T,>(a: T[], b: T[]) => [...new Set([...a, ...b])].sort();
const todayKey = () => new Date().toDateString();

/** Aktuelle Abfrage aus Seitenleiste, Suchfeld, Filter-Chips und Sortierung. */
export function useProjectQuery(): Omit<ProjectQuery, "cursor" | "limit"> {
  const { filter, kinds, groupBy } = useUiStore();
  const s = useSearchStore();
  const text = useDebounced(s.text, SEARCH_DEBOUNCE);
  const day = todayKey(); // Zeiträume wie „Heute“ beziehen sich auf den aktuellen Tag

  return useMemo(() => {
    const parsed = parseSearch(text);
    const dateField: DateField = filter === "recent" || groupBy === "updated" ? "updated" : "created";
    const range = intersect(
      presetRange(s.datePreset, new Date(), { from: s.customFrom, to: s.customTo }),
      dayRange(parsed.after, parsed.before),
    );
    const sort: ProjectSort =
      s.sort !== "auto" ? s.sort : dateField === "updated" ? "updatedDesc" : "createdDesc";
    return {
      sort,
      text: parsed.text,
      favoritesOnly: filter === "favorites" || parsed.favorites,
      kinds: union<FileKind>(kinds, parsed.kinds),
      tags: union(s.tags, parsed.tags),
      dateField,
      from: range.from,
      to: range.to,
      printers: [...s.printers].sort(),
      filaments: [...s.filaments].sort(),
      slicers: [...s.slicers].sort(),
    };
    // `day` erneuert relative Zeiträume („Heute“) nach Mitternacht
  }, [text, filter, kinds, groupBy, s.tags, s.printers, s.filaments, s.slicers, s.datePreset, s.customFrom, s.customTo, s.sort, day]);
}

/** Lädt alle Seiten nacheinander (das Raster braucht die vollständige Gruppierung). */
export function useProjects(query: Omit<ProjectQuery, "cursor" | "limit">) {
  const q = useInfiniteQuery({
    queryKey: ["projects", query],
    queryFn: ({ pageParam }) => api.search({ ...query, cursor: pageParam, limit: PAGE_SIZE }),
    initialPageParam: null as string | null,
    getNextPageParam: (last) => last.nextCursor,
    placeholderData: (prev) => prev, // beim Tippen nicht flackern
  });
  const { hasNextPage, isFetchingNextPage, fetchNextPage } = q;

  useEffect(() => {
    if (hasNextPage && !isFetchingNextPage) void fetchNextPage();
  }, [hasNextPage, isFetchingNextPage, fetchNextPage]);

  const items = useMemo(() => q.data?.pages.flatMap((p) => p.items) ?? [], [q.data]);
  return { items, total: q.data?.pages[0]?.total ?? 0, isLoading: q.isLoading, error: q.error };
}
