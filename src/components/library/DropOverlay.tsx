import { FilePlus2 } from "lucide-react";
import { t } from "@/i18n";

/** Hinweis, solange Dateien über das Fenster gezogen werden. */
export function DropOverlay({ projectName }: { projectName: string | null }) {
  return (
    <div
      className="pointer-events-none absolute inset-2 z-40 flex flex-col items-center justify-center gap-3 rounded-2xl border-2 border-dashed border-primary bg-background/85 backdrop-blur-sm motion-safe:animate-in motion-safe:fade-in"
      role="status"
    >
      <FilePlus2 className="size-10 text-primary" aria-hidden />
      <p className="text-base font-medium">
        {projectName ? t.drop.overlayProject(projectName) : t.drop.overlay}
      </p>
      <p className="max-w-sm text-center text-sm text-muted-foreground">{t.drop.overlayHint}</p>
    </div>
  );
}
