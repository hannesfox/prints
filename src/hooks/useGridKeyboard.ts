import { type RefObject, useEffect, useRef } from "react";
import type { ProjectSummary } from "@/api/types";
import { isNavKey, navigate } from "@/lib/gridNav";
import type { GridRow } from "@/lib/grouping";
import { useActionStore } from "@/store/actions";
import { useDetailStore } from "@/store/detail";
import { useUiStore } from "@/store/ui";
import { useOpenProjectInSlicer } from "./useProjectActions";

/** Fokus auf die Kachel setzen, sobald sie (nach dem Scrollen) gerendert ist. */
export function focusTile(id: string, tries = 6) {
  const el = document.querySelector<HTMLElement>(`[data-project-id="${CSS.escape(id)}"]`);
  if (el) el.focus({ preventScroll: false });
  else if (tries > 0) requestAnimationFrame(() => focusTile(id, tries - 1));
}

const isEditable = (el: Element | null) =>
  !!el && (el.matches("input, textarea, select, [contenteditable=true]") || !!el.closest("[role=dialog],[role=menu]"));

/**
 * Tastatur im Raster: Pfeile/Pos1/Ende wählen, Enter öffnet, Leertaste =
 * Schnellvorschau, Cmd/Strg+O öffnet im Slicer, Entf/Cmd+⌫ löschen.
 */
export function useGridKeyboard(
  rows: GridRow[],
  items: ProjectSummary[],
  scrollRef: RefObject<HTMLElement | null>,
  scrollToRow: (index: number) => void,
) {
  const openInSlicer = useOpenProjectInSlicer();
  const state = useRef({ rows, items, scrollToRow, openInSlicer });
  state.current = { rows, items, scrollToRow, openInSlicer };

  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if (e.defaultPrevented || useDetailStore.getState().projectId) return;
      if (useActionStore.getState().dialog || document.querySelector("[role=dialog],[role=menu]")) return;
      const active = document.activeElement;
      if (isEditable(active)) return;
      const inGrid = !active || active === document.body || !!scrollRef.current?.contains(active);
      if (!inGrid) return;

      const { rows, items, scrollToRow, openInSlicer } = state.current;
      const ui = useUiStore.getState();
      const selected = items.find((p) => p.id === ui.selectedId) ?? null;
      const mod = e.metaKey || e.ctrlKey;

      if (isNavKey(e.key) && !mod && !e.altKey) {
        const target = navigate(rows, selected?.id ?? null, e.key);
        if (!target) return;
        e.preventDefault();
        ui.setSelectedId(target.id);
        scrollToRow(target.rowIndex);
        focusTile(target.id);
        return;
      }
      if (!selected) return;
      if (e.key === " " && !mod) {
        e.preventDefault();
        if (selected.coverVersionId) useActionStore.getState().openDialog("quickLook", selected);
      } else if (e.key === "Enter" && !mod) {
        e.preventDefault();
        useDetailStore.getState().open(selected.id);
      } else if (mod && e.key.toLowerCase() === "o") {
        e.preventDefault();
        openInSlicer.mutate(selected.id);
      } else if (e.key === "Delete" || (mod && e.key === "Backspace")) {
        e.preventDefault();
        useActionStore.getState().openDialog("delete", selected);
      }
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [scrollRef]);
}
