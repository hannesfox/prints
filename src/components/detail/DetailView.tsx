import { useEffect, useRef, useState } from "react";
import { ArrowLeft } from "lucide-react";
import type { VersionInfo } from "@/api/types";
import { Button } from "@/components/ui/button";
import { useExportVersion, useProject, useRestoreVersion, useVersions } from "@/hooks/useDetail";
import { useSetCover } from "@/hooks/useCover";
import { useDefaultSlicer, useOpenInSlicer, useOpenVersionInSlicer } from "@/hooks/useSlicers";
import { errorMessage } from "@/lib/errors";
import { isMac } from "@/lib/platform";
import { cn } from "@/lib/utils";
import { useDetailStore } from "@/store/detail";
import { useUiStore } from "@/store/ui";
import { t } from "@/i18n";
import { CompareView } from "./CompareView";
import { ConfirmDialog } from "./ConfirmDialog";
import { DetailPanel } from "./DetailPanel";
import { FavoriteButton } from "./FavoriteButton";
import { LabelDialog } from "./LabelDialog";
import { ModelViewer } from "./ModelViewer";
import { ProjectMenu } from "./ProjectMenu";
import { VersionBanner } from "./VersionBanner";

export function DetailView() {
  const { projectId, fileId, versionId, compareIds, comparing, close, selectVersion, setComparing } = useDetailStore();
  const sidebarCollapsed = useUiStore((s) => s.sidebarCollapsed);
  const { data: project, error } = useProject(projectId);

  const file = project?.files.find((f) => f.id === (fileId ?? project.coverFileId)) ?? project?.files[0] ?? null;
  const { data: versions = [] } = useVersions(file?.id ?? null);
  const head = versions.find((v) => v.isHead) ?? null;
  const shown = versions.find((v) => v.id === versionId) ?? head;
  const compared = compareIds.map((id) => versions.find((v) => v.id === id)).filter((v): v is VersionInfo => !!v);

  const cover = useSetCover(projectId ?? "");
  const restore = useRestoreVersion();
  const exportVersion = useExportVersion();
  const [toRestore, setToRestore] = useState<VersionInfo | null>(null);
  const [toLabel, setToLabel] = useState<VersionInfo | null>(null);
  const nextNumber = (versions[0]?.number ?? 0) + 1;
  const { preferred } = useDefaultSlicer(file?.kind ?? null);
  const openIn = useOpenInSlicer();
  const openVersion = useOpenVersionInSlicer();
  const onOpenVersion = (v: VersionInfo) =>
    preferred && openVersion.mutate({ versionId: v.id, number: v.number, slicer: preferred });

  // Cmd/Strg+O: im Standard-Slicer öffnen
  const openShortcut = useRef<() => void>(() => undefined);
  openShortcut.current = () => {
    if (!file || !preferred) return;
    if (shown && !shown.isHead) onOpenVersion(shown);
    else if (!file.missing) openIn.mutate({ fileId: file.id, slicer: preferred });
  };
  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if ((e.metaKey || e.ctrlKey) && e.key.toLowerCase() === "o") {
        e.preventDefault();
        openShortcut.current();
      }
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, []);

  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if (e.key !== "Escape" || e.defaultPrevented || document.querySelector("[role=dialog],[role=menu]")) return;
      if (useDetailStore.getState().comparing) setComparing(false);
      else close();
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [close, setComparing]);

  const onExport = (v: VersionInfo) => file && exportVersion.mutate({ version: v, fileName: file.fileName });

  return (
    <div className="flex h-full min-w-0 flex-1 animate-in duration-200 fade-in zoom-in-[0.98] motion-reduce:animate-none">
      <div className="flex min-w-0 flex-1 flex-col">
        <header
          data-tauri-drag-region
          className={cn("flex h-12 shrink-0 items-center gap-2 border-b px-3", sidebarCollapsed && isMac && "pl-20")}
        >
          <Button variant="ghost" size="sm" onClick={close} aria-label={t.detail.back}>
            <ArrowLeft />
            {t.common.back}
          </Button>
          <h1 data-tauri-drag-region className="min-w-0 truncate text-sm font-semibold">
            {project?.name}
          </h1>
          {project && <FavoriteButton id={project.id} favorite={project.favorite} />}
          {project && <ProjectMenu project={project} />}
        </header>
        <div className="relative min-h-0 flex-1 bg-gradient-to-b from-muted/30 to-background">
          {error ? (
            <p role="alert" className="p-8 text-center text-sm text-muted-foreground">
              {errorMessage(error) || t.detail.notFound}
            </p>
          ) : comparing && compared.length === 2 && file ? (
            <CompareView a={compared[0]} b={compared[1]} kind={file.kind} onClose={() => setComparing(false)} />
          ) : (
            <>
              {shown && !shown.isHead && (
                <VersionBanner
                  version={shown}
                  onRestore={() => setToRestore(shown)}
                  onExport={() => onExport(shown)}
                  onOpenInSlicer={preferred ? () => onOpenVersion(shown) : undefined}
                  onClose={() => selectVersion(null)}
                />
              )}
              <ModelViewer versionId={shown?.id ?? null} kind={file?.kind ?? null} onCapture={(view) => cover.mutate({ view })} />
            </>
          )}
        </div>
      </div>
      {project && (
        <DetailPanel
          projectId={project.id}
          files={project.files}
          file={file}
          versions={versions}
          shown={shown}
          tags={project.tags}
          notes={project.notes}
          onRestore={setToRestore}
          onExport={onExport}
          onLabel={setToLabel}
          onOpenVersion={onOpenVersion}
        />
      )}
      <ConfirmDialog
        open={toRestore !== null}
        onOpenChange={(o) => !o && setToRestore(null)}
        title={toRestore ? t.versions.restoreTitle(toRestore.number) : ""}
        text={toRestore ? t.versions.restoreText(toRestore.number, nextNumber) : ""}
        hint={t.versions.restoreBackupHint}
        confirmLabel={t.versions.restore}
        onConfirm={() => {
          if (!toRestore) return;
          restore.mutate(toRestore.id, { onSuccess: () => selectVersion(null) });
        }}
      />
      <LabelDialog version={toLabel} onClose={() => setToLabel(null)} />
    </div>
  );
}
