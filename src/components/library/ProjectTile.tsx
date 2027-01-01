import { lazy, memo, Suspense, useEffect, useRef, useState } from "react";
import { Box, Heart } from "lucide-react";
import { thumbnailUrl } from "@/api/commands";
import type { ProjectSummary } from "@/api/types";
import { formatPrintTime, formatWeight } from "@/lib/format";
import { tileDate } from "@/lib/grouping";
import { cn } from "@/lib/utils";
import { useDetailStore } from "@/store/detail";
import { useUiStore } from "@/store/ui";
import { ErrorBoundary } from "@/components/error/ErrorBoundary";
import { canHover } from "./hover";
import { ProjectContextMenu } from "./ProjectContextMenu";

const HoverPreview = lazy(() => import("./HoverPreview").then((m) => ({ default: m.HoverPreview })));
import { t } from "@/i18n";

interface Props {
  project: ProjectSummary;
  dateField: "createdAt" | "updatedAt";
}

function Preview({ project }: { project: ProjectSummary }) {
  const [failed, setFailed] = useState<string | null>(null);
  const path = project.thumbnailPath;
  if (path && failed !== path) {
    return (
      <img
        src={thumbnailUrl(path)}
        alt=""
        loading="lazy"
        decoding="async"
        draggable={false}
        onError={() => setFailed(path)}
        className="size-full object-contain p-[6%]"
      />
    );
  }
  if (project.thumbnailPending) {
    return (
      <div
        role="img"
        aria-label={t.library.loadingPreview}
        className="size-full animate-pulse bg-gradient-to-br from-muted to-muted/40 motion-reduce:animate-none"
      />
    );
  }
  return (
    <div role="img" aria-label={t.library.noPreview} className="flex size-full items-center justify-center">
      <Box className="size-1/3 text-muted-foreground/40" strokeWidth={1.25} />
    </div>
  );
}

const HOVER_DELAY = 400;

/** Hover nach 400 ms → Live-3D (global höchstens eine Kachel). */
function useHoverLive(project: ProjectSummary) {
  const live = useUiStore((s) => s.hoverId === project.id);
  const timer = useRef<ReturnType<typeof setTimeout>>(undefined);
  const enabled = canHover(project);
  useEffect(() => () => clearTimeout(timer.current), []);
  const onPointerEnter = () => {
    if (!enabled) return;
    timer.current = setTimeout(() => useUiStore.getState().setHoverId(project.id), HOVER_DELAY);
  };
  const onPointerLeave = () => {
    clearTimeout(timer.current);
    if (useUiStore.getState().hoverId === project.id) useUiStore.getState().setHoverId(null);
  };
  return { live, onPointerEnter, onPointerLeave };
}

/** Druckzeit und Gewicht, soweit der Slicer sie angibt. */
function PrintFacts({ project }: { project: ProjectSummary }) {
  const facts = [
    project.printTimeS ? formatPrintTime(project.printTimeS) : null,
    project.weightG ? formatWeight(project.weightG, project.weightEstimated) : null,
  ].filter(Boolean);
  if (facts.length === 0) return null;
  const text = facts.join(" · ");
  return (
    <p className="truncate text-xs font-medium tabular-nums" title={text}>
      {text}
    </p>
  );
}

const badge = "rounded-md bg-background/80 px-1.5 py-0.5 text-[10px] leading-none font-semibold backdrop-blur-sm";

export const ProjectTile = memo(function ProjectTile({ project, dateField }: Props) {
  const { live, onPointerEnter, onPointerLeave } = useHoverLive(project);
  const selected = useUiStore((s) => s.selectedId === project.id);
  const select = () => useUiStore.getState().setSelectedId(project.id);
  return (
    <ProjectContextMenu project={project}>
    <button
      type="button"
      data-project-id={project.id}
      className="group flex min-w-0 flex-col gap-1.5 rounded-xl text-left outline-none"
      aria-label={project.name}
      aria-current={selected || undefined}
      onClick={(e) => {
        if (e.detail > 0) {
          // Mit der Maus geöffnet: nach dem Zurückkommen keinen Auswahlrahmen zeigen.
          e.currentTarget.blur();
          useUiStore.getState().setSelectedId(null);
        } else select();
        useUiStore.getState().setHoverId(null);
        useDetailStore.getState().open(project.id);
      }}
      onFocus={select}
      onContextMenu={select}
      // Leertaste = Schnellvorschau (im Raster-Hook), nicht „Klick“.
      onKeyUp={(e) => e.key === " " && e.preventDefault()}
      onPointerEnter={onPointerEnter}
      onPointerLeave={onPointerLeave}
    >
      <div
        className={cn(
          "relative aspect-square w-full overflow-hidden rounded-xl bg-muted/50 ring-1 ring-border/60",
          "transition-shadow duration-200 group-hover:shadow-md motion-reduce:transition-none",
          selected && "ring-2 ring-primary/70",
          "group-focus-visible:ring-2 group-focus-visible:ring-primary",
        )}
      >
        <Preview project={project} />
        {live && (
          <ErrorBoundary area="Live-Vorschau" fallback={() => null}>
            <Suspense fallback={null}>
              <HoverPreview project={project} />
            </Suspense>
          </ErrorBoundary>
        )}
        <div className="absolute top-1.5 left-1.5 flex gap-1">
          {project.kinds.map((k) => (
            <span key={k} className={cn(badge, "text-muted-foreground uppercase")}>
              {k}
            </span>
          ))}
        </div>
        {project.favorite && (
          <Heart
            aria-label={t.library.favorite}
            className="absolute top-1.5 right-1.5 size-4 fill-red-500 text-red-500 drop-shadow"
          />
        )}
        {project.versionCount > 1 && (
          <span
            title={t.library.versionCount(project.versionCount)}
            className={cn(badge, "absolute right-1.5 bottom-1.5 text-primary")}
          >
            {t.library.versionBadge(project.versionCount)}
          </span>
        )}
      </div>
      <div className="min-w-0 px-0.5">
        <p className="truncate text-sm leading-tight font-medium" title={project.name}>
          {project.name}
        </p>
        <p className="text-xs text-muted-foreground">{tileDate(project[dateField])}</p>
        <PrintFacts project={project} />
      </div>
    </button>
    </ProjectContextMenu>
  );
});
