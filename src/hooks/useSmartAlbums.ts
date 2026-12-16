import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { toast } from "sonner";
import * as api from "@/api/commands";
import type { SmartAlbum } from "@/api/types";
import { errorMessage } from "@/lib/errors";
import { type AlbumQuery, captureQuery, parseAlbumQuery, sameQuery } from "@/lib/smartAlbum";
import { useSearchStore } from "@/store/search";
import { useUiStore } from "@/store/ui";
import { t } from "@/i18n";

const KEY = ["smartAlbums"] as const;

export function useSmartAlbums() {
  return useQuery({ queryKey: KEY, queryFn: api.listSmartAlbums });
}

/** Aktuelle Suche + Filter als Albumabfrage. */
export function useCurrentQuery(): AlbumQuery {
  const s = useSearchStore();
  const { filter, kinds } = useUiStore();
  return captureQuery({ ...s, favorites: filter === "favorites", kinds });
}

/** Album, dessen Abfrage genau dem aktuellen Zustand entspricht (für die Markierung). */
export function useActiveAlbum(): SmartAlbum | undefined {
  const { data: albums = [] } = useSmartAlbums();
  const current = useCurrentQuery();
  const view = useUiStore((s) => s.view);
  if (view !== "library") return undefined;
  return albums.find((a) => sameQuery(parseAlbumQuery(a.query), current));
}

/** Album öffnen: Suche, Filter und Seitenleiste auf seine Abfrage setzen. */
export function applyAlbum(album: SmartAlbum) {
  const q = parseAlbumQuery(album.query);
  useSearchStore.setState({
    text: q.text,
    tags: q.tags,
    printers: q.printers,
    filaments: q.filaments,
    slicers: q.slicers,
    datePreset: q.datePreset,
    customFrom: q.customFrom,
    customTo: q.customTo,
    sort: q.sort,
  });
  const ui = useUiStore.getState();
  ui.setFilter(q.favorites ? "favorites" : "all");
  ui.setKinds(q.kinds);
}

function useInvalidate() {
  const qc = useQueryClient();
  return () => qc.invalidateQueries({ queryKey: KEY });
}

export function useCreateSmartAlbum() {
  const invalidate = useInvalidate();
  return useMutation({
    mutationFn: ({ name, query }: { name: string; query: AlbumQuery }) =>
      api.createSmartAlbum(name, { ...query }),
    onSuccess: (album) => {
      void invalidate();
      toast.success(t.albums.created(album.name));
    },
    onError: (e) => toast.error(errorMessage(e)),
  });
}

export function useUpdateSmartAlbum() {
  const invalidate = useInvalidate();
  return useMutation({
    mutationFn: ({ album, name, query }: { album: SmartAlbum; name?: string; query?: AlbumQuery }) =>
      api.updateSmartAlbum(album.id, { name, query: query ? { ...query } : undefined }),
    onSuccess: (_, v) => {
      void invalidate();
      if (v.query) toast.success(t.albums.updated(v.name ?? v.album.name));
    },
    onError: (e) => toast.error(errorMessage(e)),
  });
}

export function useDeleteSmartAlbum() {
  const invalidate = useInvalidate();
  return useMutation({
    mutationFn: (album: SmartAlbum) => api.deleteSmartAlbum(album.id),
    onSuccess: (_, album) => {
      void invalidate();
      toast.success(t.albums.deleted(album.name));
    },
    onError: (e) => toast.error(errorMessage(e)),
  });
}
