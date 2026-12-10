import type { FileKind, SlicerInfo } from "@/api/types";

/** Wie im Backend (`slicer::resolve`): Standard für den Typ, sonst der erste. */
export function defaultSlicerFor(
  kind: FileKind,
  slicers: SlicerInfo[],
  defaults: Partial<Record<FileKind, string>>,
): SlicerInfo | null {
  const id = defaults[kind];
  return slicers.find((s) => s.id === id) ?? slicers[0] ?? null;
}

/** Vorschlag für den Namen eines eigenen Slicers aus dem Pfad. */
export function nameFromPath(path: string): string {
  const base = path.split(/[\\/]/).filter(Boolean).pop() ?? path;
  return base.replace(/\.(app|exe|appimage)$/i, "");
}
