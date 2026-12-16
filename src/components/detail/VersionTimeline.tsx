import type { ReactNode } from "react";
import { Tag } from "lucide-react";
import type { VersionInfo } from "@/api/types";
import { versionMessage } from "@/lib/versionMessage";
import { formatVersionDate } from "@/lib/format";
import { cn } from "@/lib/utils";
import { t } from "@/i18n";

interface Props {
  /** Neueste zuerst */
  versions: VersionInfo[];
  /** Angezeigte Version */
  selectedId: string | null;
  compareIds: string[];
  onSelect: (id: string) => void;
  onToggleCompare: (id: string) => void;
  actions?: (v: VersionInfo) => ReactNode;
  now?: Date;
}

/** Vertikale Zeitleiste wie ein Git-Log. */
export function VersionTimeline({ versions, selectedId, compareIds, onSelect, onToggleCompare, actions, now }: Props) {
  const words = { today: t.versions.today, yesterday: t.versions.yesterday };
  return (
    <ol className="relative">
      {versions.map((v, i) => {
        const selected = v.id === selectedId;
        return (
          <li key={v.id} className="group/row relative flex gap-2 pb-1">
            <input
              type="checkbox"
              className="mt-2.5 size-3.5 accent-primary opacity-40 transition-opacity group-hover/row:opacity-100 checked:opacity-100 focus-visible:opacity-100"
              checked={compareIds.includes(v.id)}
              onChange={() => onToggleCompare(v.id)}
              aria-label={t.versions.compareSelect(v.number)}
            />
            <div className="relative flex w-3 justify-center" aria-hidden>
              {i < versions.length - 1 && <span className="absolute top-4 bottom-[-4px] w-px bg-border" />}
              <span
                className={cn(
                  "relative mt-2.5 size-2.5 rounded-full border-2",
                  v.isHead ? "border-primary bg-primary" : "border-muted-foreground/50 bg-background",
                )}
              />
            </div>
            <button
              type="button"
              onClick={() => onSelect(v.id)}
              aria-current={selected ? "true" : undefined}
              className={cn(
                "min-w-0 flex-1 rounded-md px-2 py-1.5 text-left transition-colors duration-150",
                selected ? "bg-accent" : "hover:bg-accent/60",
              )}
            >
              <div className="flex items-baseline gap-2 text-sm">
                <span className="font-semibold tabular-nums">v{v.number}</span>
                <span className="truncate text-xs text-muted-foreground">{formatVersionDate(v.createdAt, now, words)}</span>
                {v.isHead && <span className="ml-auto text-[10px] font-medium text-primary uppercase">{t.versions.current}</span>}
              </div>
              <p className="truncate text-xs text-muted-foreground">{versionMessage(v.message)}</p>
              {(v.label || v.restoredFromNumber !== null) && (
                <div className="mt-1 flex flex-wrap gap-1.5 text-[11px]">
                  {v.label && (
                    <span className="flex items-center gap-1 rounded bg-primary/10 px-1.5 text-primary">
                      <Tag className="size-3" />„{v.label}“
                    </span>
                  )}
                  {v.restoredFromNumber !== null && (
                    <span className="text-muted-foreground">{t.versions.restoredFrom(v.restoredFromNumber)}</span>
                  )}
                </div>
              )}
            </button>
            {actions && <div className="pt-1">{actions(v)}</div>}
          </li>
        );
      })}
    </ol>
  );
}
