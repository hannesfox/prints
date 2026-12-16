// Ergebnis eines Drag & Drop als kurzer Toast-Text.
import type { DropReport } from "@/api/types";
import { type Messages, t } from "@/i18n";

export interface DropSummary {
  text: string;
  /** success: etwas übernommen · warning: nichts übernommen / Fehler */
  tone: "success" | "warning";
}

export function dropSummary(r: DropReport, m: Messages = t): DropSummary {
  const parts: string[] = [];
  if (r.newProjects.length > 0) parts.push(m.drop.newProjects(r.newProjects.length));
  else if (r.filesAdded > 0) parts.push(m.drop.filesAdded(r.filesAdded));
  if (r.newVersions > 0) parts.push(m.drop.newVersions(r.newVersions));
  if (r.unchanged > 0) parts.push(m.drop.unchanged(r.unchanged));
  if (r.skipped.length > 0) parts.push(m.drop.skipped(r.skipped.length));
  if (r.errors.length > 0) parts.push(m.drop.errors(r.errors.length));
  const changed = r.newProjects.length + r.filesAdded + r.newVersions > 0;
  if (!changed && r.unchanged === 0 && r.errors.length === 0) return { text: m.drop.nothing, tone: "warning" };
  return { text: parts.join(" · "), tone: r.errors.length > 0 || !changed ? "warning" : "success" };
}
