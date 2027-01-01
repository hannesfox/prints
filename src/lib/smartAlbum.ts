// Intelligente Alben: Schnappschuss von Suche + Filtern. Das Backend speichert
// das Objekt unverändert; gelesen wird tolerant (alte/fremde Felder ignorieren).
import { KIND_IDS } from "./kinds";
import type { FileKind } from "@/api/types";
import type { DatePreset } from "@/lib/dateRange";
import type { SortChoice } from "@/store/search";

export interface AlbumQuery {
  text: string;
  tags: string[];
  printers: string[];
  filaments: string[];
  slicers: string[];
  datePreset: DatePreset;
  customFrom: string;
  customTo: string;
  sort: SortChoice;
  favorites: boolean;
  kinds: FileKind[];
}

const PRESETS: DatePreset[] = ["all", "today", "7d", "30d", "year", "custom"];
const SORTS: SortChoice[] = ["auto", "createdDesc", "updatedDesc", "nameAsc", "printTimeDesc", "weightDesc", "versionsDesc"];

const strings = (v: unknown): string[] =>
  Array.isArray(v) ? [...new Set(v.filter((x): x is string => typeof x === "string"))].sort() : [];
const str = (v: unknown): string => (typeof v === "string" ? v : "");
const oneOf = <T extends string>(v: unknown, allowed: T[], fallback: T): T =>
  allowed.includes(v as T) ? (v as T) : fallback;

/** Gespeichertes JSON → vollständige, normalisierte Abfrage. */
export function parseAlbumQuery(raw: Record<string, unknown>): AlbumQuery {
  return {
    text: str(raw.text).trim(),
    tags: strings(raw.tags),
    printers: strings(raw.printers),
    filaments: strings(raw.filaments),
    slicers: strings(raw.slicers),
    datePreset: oneOf(raw.datePreset, PRESETS, "all"),
    customFrom: str(raw.customFrom),
    customTo: str(raw.customTo),
    sort: oneOf(raw.sort, SORTS, "auto"),
    favorites: raw.favorites === true,
    kinds: strings(raw.kinds).filter((k): k is FileKind => KIND_IDS.includes(k as FileKind)),
  };
}

/** Aktueller Zustand (Suchfeld, Filter, Seitenleiste) als Albumabfrage. */
export function captureQuery(s: {
  text: string;
  tags: string[];
  printers: string[];
  filaments: string[];
  slicers: string[];
  datePreset: DatePreset;
  customFrom: string;
  customTo: string;
  sort: SortChoice;
  favorites: boolean;
  kinds: FileKind[];
}): AlbumQuery {
  return parseAlbumQuery({ ...s });
}

/** Zeigt die Abfrage überhaupt eine Auswahl (sonst wäre das Album = „Alle“)? */
export function isFiltering(q: AlbumQuery): boolean {
  return (
    q.text !== "" ||
    q.favorites ||
    q.datePreset !== "all" ||
    q.tags.length + q.printers.length + q.filaments.length + q.slicers.length + q.kinds.length > 0
  );
}

export function sameQuery(a: AlbumQuery, b: AlbumQuery): boolean {
  return JSON.stringify(a) === JSON.stringify(b);
}
