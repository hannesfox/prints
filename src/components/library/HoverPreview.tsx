import type { ProjectSummary } from "@/api/types";
import { useModel } from "@/hooks/useDetail";
import { useResolvedTheme } from "@/hooks/useTheme";
import { LARGE_TRIANGLES } from "@/three/loaders";
import { ModelScene } from "@/three/ModelScene";

const reducedMotion = () => window.matchMedia?.("(prefers-reduced-motion: reduce)").matches ?? false;

/** Live-3D in der Kachel. Wird nur für die eine gehoverte Kachel gerendert. */
export function HoverPreview({ project }: { project: ProjectSummary }) {
  const { data: model } = useModel(project.coverVersionId, project.coverKind);
  const dark = useResolvedTheme() === "dark";
  if (!model || model.triangles > LARGE_TRIANGLES) return null;
  return (
    <div className="pointer-events-none absolute inset-0 animate-in bg-muted duration-200 fade-in motion-reduce:animate-none">
      <ModelScene model={model} spin={!reducedMotion()} grid={false} dark={dark} />
    </div>
  );
}
