import { type ReactNode, useCallback, useEffect, useMemo, useRef } from "react";
import { defaultRangeExtractor, type Range, useVirtualizer } from "@tanstack/react-virtual";
import { SearchX } from "lucide-react";
import { useElementWidth } from "@/hooks/useElementWidth";
import { useProjectQuery, useProjects } from "@/hooks/useProjects";
import { useWheelZoom } from "@/hooks/useWheelZoom";
import { useGridKeyboard } from "@/hooks/useGridKeyboard";
import { errorMessage } from "@/lib/errors";
import { buildRows, type DateField, headerIndexFor } from "@/lib/grouping";
import { useUiStore } from "@/store/ui";
import { t } from "@/i18n/de";
import { DateSectionHeader } from "./DateSectionHeader";
import { ResetButton } from "@/components/search/FilterBar";
import { ProjectTile } from "./ProjectTile";

const PAD_X = 24; // entspricht px-6
const GAP = 16;
const HEADER_H = 48;
const CAPTION_H = 44;

export function LibraryGrid() {
  const scrollRef = useRef<HTMLDivElement>(null);
  const width = useElementWidth(scrollRef);
  useWheelZoom(scrollRef);

  const columns = useUiStore((s) => s.columns);
  const query = useProjectQuery();
  const { items, isLoading, error } = useProjects(query);
  const field: DateField | null =
    query.sort === "updatedDesc" ? "updatedAt" : query.sort === "createdDesc" ? "createdAt" : null;
  const tileDateField: DateField = field ?? (query.dateField === "updated" ? "updatedAt" : "createdAt");

  const rows = useMemo(() => buildRows(items, columns, field), [items, columns, field]);
  const tile = Math.max(40, (width - 2 * PAD_X - GAP * (columns - 1)) / columns);
  const rowH = tile + CAPTION_H + GAP;

  const activeHeader = useRef(-1);
  const rangeExtractor = useCallback(
    (range: Range) => {
      activeHeader.current = headerIndexFor(rows, range.startIndex);
      const next = new Set([...(activeHeader.current >= 0 ? [activeHeader.current] : []), ...defaultRangeExtractor(range)]);
      return [...next].sort((a, b) => a - b);
    },
    [rows],
  );

  const virtualizer = useVirtualizer({
    count: rows.length,
    getScrollElement: () => scrollRef.current,
    estimateSize: (i) => (rows[i]?.kind === "header" ? HEADER_H : rowH),
    getItemKey: (i) => rows[i]?.key ?? i,
    overscan: 3,
    rangeExtractor,
  });

  useEffect(() => virtualizer.measure(), [virtualizer, rowH, rows]);
  useGridKeyboard(rows, items, scrollRef, (index) => virtualizer.scrollToIndex(index, { align: "auto" }));

  let message: ReactNode = null;
  if (error) {
    message = <p role="alert" className="text-destructive">{errorMessage(error) || t.library.loadError}</p>;
  } else if (!isLoading && items.length === 0) {
    message = (
      <>
        <SearchX className="size-8 text-muted-foreground" strokeWidth={1.5} />
        <p className="font-medium">{t.search.noHits}</p>
        <p className="text-sm text-muted-foreground">{t.search.noHitsHint}</p>
        <ResetButton />
      </>
    );
  }

  return (
    <div ref={scrollRef} className="h-full overflow-y-auto overscroll-contain">
      {message ? (
        <div className="flex h-full flex-col items-center justify-center gap-2 px-8 text-center">{message}</div>
      ) : (
        <div className="relative w-full pb-6" style={{ height: virtualizer.getTotalSize() }}>
          {virtualizer.getVirtualItems().map((v) => {
            const row = rows[v.index];
            if (!row) return null;
            if (row.kind === "header") {
              const sticky = v.index === activeHeader.current;
              return (
                <div
                  key={v.key}
                  className={sticky ? "sticky top-0 z-10" : "absolute inset-x-0 top-0"}
                  style={{ height: HEADER_H, ...(sticky ? {} : { transform: `translateY(${v.start}px)` }) }}
                >
                  <DateSectionHeader label={row.label} count={row.count} sticky={sticky} />
                </div>
              );
            }
            return (
              <div
                key={v.key}
                className="absolute inset-x-0 top-0 grid px-6"
                style={{
                  height: rowH,
                  transform: `translateY(${v.start}px)`,
                  gridTemplateColumns: `repeat(${columns}, minmax(0, 1fr))`,
                  columnGap: GAP,
                }}
              >
                {row.items.map((p) => (
                  <ProjectTile key={p.id} project={p} dateField={tileDateField} />
                ))}
              </div>
            );
          })}
        </div>
      )}
    </div>
  );
}
