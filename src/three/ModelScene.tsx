// Gemeinsame 3D-Szene: Licht, Druckbett-Raster, Kamera-Einpassung, OrbitControls.
import { type RefObject, useEffect, useMemo, useRef } from "react";
import { Canvas, useFrame, useThree } from "@react-three/fiber";
import { Grid, OrbitControls } from "@react-three/drei";
import { type Camera, type Group, type Object3D, PerspectiveCamera, Vector3 } from "three";
import type { ViewPreset } from "@/store/detail";
import type { CameraLink, LinkedView } from "./cameraLink";
import { cloneForViewer, disposeMaterials, type LoadedModel, setWireframe } from "./loaders";

const DIRECTIONS: Record<ViewPreset, Vector3> = {
  front: new Vector3(0, 0.12, 1),
  top: new Vector3(0, 1, 0.0001),
  iso: new Vector3(1, 0.85, 1.1),
};

type Controls = LinkedView["controls"] & {
  addEventListener: (t: "change", f: () => void) => void;
  removeEventListener: (t: "change", f: () => void) => void;
};

function FitCamera({ model, view, nonce }: { model: LoadedModel; view: ViewPreset; nonce: number }) {
  const camera = useThree((s) => s.camera) as Camera;
  const controls = useThree((s) => s.controls) as unknown as Controls | null;
  const invalidate = useThree((s) => s.invalidate);
  useEffect(() => {
    if (!(camera instanceof PerspectiveCamera)) return;
    const r = model.radius;
    const center = model.center.clone();
    const dist = (r / Math.sin(((camera.fov / 2) * Math.PI) / 180)) * 1.1;
    camera.position.copy(center).addScaledVector(DIRECTIONS[view].clone().normalize(), dist);
    camera.near = Math.max(dist / 200, 0.01);
    camera.far = dist * 50;
    camera.updateProjectionMatrix();
    camera.lookAt(center);
    controls?.target.copy(center);
    controls?.update();
    invalidate();
  }, [camera, controls, invalidate, model, view, nonce]);
  return null;
}

function Link({ link }: { link: CameraLink }) {
  const camera = useThree((s) => s.camera);
  const controls = useThree((s) => s.controls) as unknown as Controls | null;
  const invalidate = useThree((s) => s.invalidate);
  useEffect(() => {
    if (!controls) return;
    const view: LinkedView = { camera, controls, invalidate };
    const remove = link.add(view);
    const onChange = () => link.sync(view);
    controls.addEventListener("change", onChange);
    return () => {
      controls.removeEventListener("change", onChange);
      remove();
    };
  }, [camera, controls, invalidate, link]);
  return null;
}

/** Drahtgitter umschalten und sofort neu zeichnen (Canvas rendert nur bei Bedarf). */
function Wireframe({ object, on }: { object: Object3D; on: boolean }) {
  const invalidate = useThree((s) => s.invalidate);
  useEffect(() => {
    setWireframe(object, on);
    invalidate();
  }, [object, on, invalidate]);
  return null;
}

function Spin({ target }: { target: Object3D }) {
  useFrame((_, dt) => {
    target.rotation.y += dt * 0.6;
  });
  return null;
}

/** Nimmt die aktuelle Ansicht ohne Druckbett-Raster auf. */
export type CaptureView = () => HTMLCanvasElement;

function Capture({ target, grid }: { target: RefObject<CaptureView | null>; grid: RefObject<Group | null> }) {
  const { gl, scene, camera, invalidate } = useThree();
  useEffect(() => {
    target.current = () => {
      const canvas = document.createElement("canvas");
      canvas.width = gl.domElement.width;
      canvas.height = gl.domElement.height;
      if (grid.current) grid.current.visible = false;
      try {
        // Sofort kopieren: WebGL verwirft das Bild nach diesem Arbeitsschritt.
        gl.render(scene, camera);
        canvas.getContext("2d")?.drawImage(gl.domElement, 0, 0);
      } finally {
        if (grid.current) grid.current.visible = true;
        invalidate();
      }
      return canvas;
    };
    return () => {
      target.current = null;
    };
  }, [camera, gl, grid, invalidate, scene, target]);
  return null;
}

export interface ModelSceneProps {
  model: LoadedModel;
  view?: ViewPreset;
  /** Erhöhen = Ansicht zurücksetzen */
  viewNonce?: number;
  wireframe?: boolean;
  /** Langsame Auto-Rotation, keine Bedienung (Hover-Vorschau) */
  spin?: boolean;
  grid?: boolean;
  dark?: boolean;
  link?: CameraLink;
  onReset?: () => void;
  captureRef?: RefObject<CaptureView | null>;
}

export function ModelScene({ model, view = "iso", viewNonce = 0, wireframe = false, spin = false, grid = true, dark = false, link, onReset, captureRef }: ModelSceneProps) {
  const object = useMemo(() => cloneForViewer(model), [model]);
  useEffect(() => () => disposeMaterials(object), [object]);
  const r = model.radius;
  const gridRef = useRef<Group>(null);

  return (
    <Canvas
      frameloop={spin ? "always" : "demand"}
      dpr={[1, 2]}
      gl={{ antialias: true, alpha: true }}
      camera={{ fov: 35, position: [r, r, r] }}
      onDoubleClick={onReset}
      style={{ touchAction: "none" }}
    >
      <hemisphereLight args={[0xffffff, dark ? 0x30343a : 0xb9c0c8, 1.1]} />
      <directionalLight position={[1, 2, 1.4]} intensity={1.8} />
      <directionalLight position={[-1.2, 0.6, -1]} intensity={0.5} />
      <primitive object={object} />
      <Wireframe object={object} on={wireframe} />
      {spin && <Spin target={object} />}
      {grid && (
        <group ref={gridRef}>
          <Grid
            infiniteGrid
            cellSize={10}
            sectionSize={50}
            cellThickness={0.6}
            sectionThickness={1}
            cellColor={dark ? "#3a3f46" : "#d4d8dd"}
            sectionColor={dark ? "#4b525b" : "#b9bfc6"}
            fadeDistance={Math.max(r * 12, 300)}
            fadeStrength={1.5}
            position={[0, -0.01, 0]}
          />
        </group>
      )}
      <OrbitControls makeDefault enableDamping={!spin} enabled={!spin} />
      <FitCamera model={model} view={view} nonce={viewNonce} />
      {link && <Link link={link} />}
      {captureRef && <Capture target={captureRef} grid={gridRef} />}
    </Canvas>
  );
}
