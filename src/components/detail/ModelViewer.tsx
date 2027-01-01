import { type ReactNode, useMemo, useRef, useState } from "react";
import { Loader2, TriangleAlert } from "lucide-react";
import type { FileKind } from "@/api/types";
import { useModel } from "@/hooks/useDetail";
import { useResolvedTheme } from "@/hooks/useTheme";
import type { CameraLink } from "@/three/cameraLink";
import { LARGE_TRIANGLES, plateModel } from "@/three/loaders";
import { CrashNotice } from "@/components/error/CrashNotice";
import { ErrorBoundary } from "@/components/error/ErrorBoundary";
import { PlateTabs } from "./PlateTabs";
import { type CaptureView, ModelScene } from "@/three/ModelScene";
import type { ViewPreset } from "@/store/detail";
import { numberLocale, t } from "@/i18n";
import { ViewerToolbar } from "./ViewerToolbar";

interface Props {
  versionId: string | null;
  kind: FileKind | null;
  link?: CameraLink;
  toolbar?: boolean;
  /** Gesetzt = Knopf „Ansicht als Titelbild“ */
  onCapture?: (view: HTMLCanvasElement) => void;
}

function Notice({ icon, text }: { icon: ReactNode; text: string }) {
  return (
    <div className="flex h-full flex-col items-center justify-center gap-3 px-8 text-center text-sm text-muted-foreground">
      {icon}
      <p className="max-w-sm">{text}</p>
    </div>
  );
}

function Viewer({ versionId, kind, link, toolbar = true, onCapture }: Props) {
  const capture = useRef<CaptureView>(null);
  const { data: model, isLoading, error } = useModel(versionId, kind);
  const [view, setView] = useState<ViewPreset>("iso");
  const [nonce, setNonce] = useState(0);
  const [wireframe, setWireframe] = useState(false);
  const dark = useResolvedTheme() === "dark";
  const [plateSel, setPlateSel] = useState<{ versionId: string | null; plate: number | null }>({ versionId, plate: null });
  const plate = plateSel.versionId === versionId ? plateSel.plate : null;
  const shownModel = useMemo(() => {
    if (!model || plate === null) return model;
    try {
      return plateModel(model, plate);
    } catch {
      return model; // leere Platte → alles zeigen
    }
  }, [model, plate]);

  if (error) return <Notice icon={<TriangleAlert className="size-8 text-destructive" />} text={kind === "gcode" ? t.gcode.noPaths : t.viewer.error} />;
  if (isLoading || !model || !shownModel) {
    return (
      <div role="status" className="flex h-full items-center justify-center gap-2 text-sm text-muted-foreground">
        <Loader2 className="size-4 animate-spin motion-reduce:animate-none" />
        {kind === "step" ? t.viewer.convertingStep : t.viewer.loading}
      </div>
    );
  }

  return (
    <div className="relative h-full" title={t.viewer.resetHint}>
      <ModelScene
        model={shownModel}
        view={view}
        viewNonce={nonce}
        wireframe={wireframe}
        dark={dark}
        link={link}
        captureRef={capture}
        onReset={() => setNonce((n) => n + 1)}
      />
      {toolbar && (
        <div className="absolute inset-x-0 bottom-3 flex items-center justify-center gap-3">
          <ViewerToolbar
            view={view}
            onView={(v) => {
              setView(v);
              setNonce((n) => n + 1);
            }}
            wireframe={wireframe}
            onWireframe={kind === "gcode" ? undefined : setWireframe}
            onCapture={onCapture && (() => capture.current && onCapture(capture.current()))}
          />
        </div>
      )}
      {toolbar && model.plates && (
        <PlateTabs
          plates={model.plates}
          value={plate}
          onChange={(p) => {
            setPlateSel({ versionId, plate: p });
            setNonce((n) => n + 1);
          }}
        />
      )}
      {model.triangles > LARGE_TRIANGLES && (
        <p className="absolute top-3 left-3 rounded-md bg-muted/80 px-2 py-1 text-xs text-muted-foreground">
          {t.viewer.largeModel(model.triangles.toLocaleString(numberLocale))}
        </p>
      )}
    </div>
  );
}

/** 3D-Ansicht einer Version. Stürzt die Darstellung ab, bleibt der Rest (Verlauf, Export …) bedienbar. */
export function ModelViewer(props: Props) {
  return (
    <ErrorBoundary
      area="3D-Ansicht"
      resetKey={props.versionId}
      fallback={(retry) => <CrashNotice title={t.viewer.error} actionLabel={t.updater.retry} onAction={retry} />}
    >
      <Viewer {...props} />
    </ErrorBoundary>
  );
}
