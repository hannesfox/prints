import { memo, useState } from "react";
import { Box, Heart } from "lucide-react";
import { thumbnailUrl } from "@/api/commands";
import type { ProjectSummary } from "@/api/types";
import { tileDate } from "@/lib/grouping";
import { cn } from "@/lib/utils";
import { t } from "@/i18n/de";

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

const badge = "rounded-md bg-background/80 px-1.5 py-0.5 text-[10px] leading-none font-semibold backdrop-blur-sm";

export const ProjectTile = memo(function ProjectTile({ project, dateField }: Props) {
  return (
    <article className="group flex min-w-0 flex-col gap-1.5" aria-label={project.name}>
      <div
        className={cn(
          "relative aspect-square overflow-hidden rounded-xl bg-muted/50 ring-1 ring-border/60",
          "transition-shadow duration-200 group-hover:shadow-md motion-reduce:transition-none",
        )}
      >
        <Preview project={project} />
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
      </div>
    </article>
  );
});
