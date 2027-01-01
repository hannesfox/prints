import type { ProjectSummary } from "@/api/types";

/** Größere Dateien bekommen keine Hover-Vorschau (nur Vorschaubild). */
export const HOVER_MAX_BYTES = 40 * 1024 * 1024;

export function canHover(p: ProjectSummary): boolean {
  return (
    !!p.coverVersionId &&
    (p.coverKind === "3mf" || p.coverKind === "stl" || p.coverKind === "obj") &&
    (p.coverSize ?? Infinity) <= HOVER_MAX_BYTES
  );
}
