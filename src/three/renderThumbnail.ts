// Unsichtbarer Offscreen-Renderer für fehlende Vorschaubilder (CLAUDE.md 10.3):
// ein WebGL-Kontext für alle Bilder, 512×512 PNG mit transparentem Hintergrund.
import {
  DirectionalLight,
  HemisphereLight,
  PerspectiveCamera,
  Scene,
  Vector3,
  WebGLRenderer,
} from "three";
import type { LoadedModel } from "./loaders";

export const THUMBNAIL_SIZE = 512;
const FOV = 30;
/** Isometrische Blickrichtung (wie die „Iso“-Ansicht im Viewer). */
const ISO = new Vector3(1, 0.85, 1.1).normalize();

let renderer: WebGLRenderer | null = null;

function getRenderer(): WebGLRenderer {
  if (renderer) return renderer;
  const canvas = document.createElement("canvas");
  const r = new WebGLRenderer({ canvas, alpha: true, antialias: true, preserveDrawingBuffer: true });
  r.setPixelRatio(1);
  r.setSize(THUMBNAIL_SIZE, THUMBNAIL_SIZE, false);
  r.setClearColor(0x000000, 0);
  canvas.addEventListener("webglcontextlost", () => {
    // Beim nächsten Bild neu anlegen.
    if (renderer === r) renderer = null;
    r.dispose();
  });
  renderer = r;
  return r;
}

/** Kameraposition, die die Bounding-Sphere vollständig ins Bild bringt. */
export function fitCamera(camera: PerspectiveCamera, model: Pick<LoadedModel, "radius" | "center">) {
  const dist = (model.radius / Math.sin(((camera.fov / 2) * Math.PI) / 180)) * 1.02;
  camera.position.copy(model.center).addScaledVector(ISO, dist);
  camera.near = Math.max(dist / 200, 0.01);
  camera.far = dist * 10;
  camera.lookAt(model.center);
  camera.updateProjectionMatrix();
}

/** Rendert das (normalisierte) Modell und liefert ein PNG. Das Modell bleibt unverändert. */
export async function renderThumbnail(model: LoadedModel): Promise<Uint8Array> {
  const r = getRenderer();
  const scene = new Scene();
  scene.add(new HemisphereLight(0xffffff, 0xb9c0c8, 1.1));
  const key = new DirectionalLight(0xffffff, 1.8);
  key.position.set(1, 2, 1.4);
  const fill = new DirectionalLight(0xffffff, 0.5);
  fill.position.set(-1.2, 0.6, -1);
  scene.add(key, fill);

  const parent = model.object.parent;
  scene.add(model.object);
  try {
    const camera = new PerspectiveCamera(FOV, 1, 0.1, 1000);
    fitCamera(camera, model);
    r.render(scene, camera);
    // toBlob kopiert das Bild beim Aufruf; der Renderer ist danach wieder frei.
    const blob = await new Promise<Blob | null>((res) => r.domElement.toBlob(res, "image/png"));
    if (!blob) throw new Error("PNG konnte nicht erzeugt werden");
    return new Uint8Array(await blob.arrayBuffer());
  } finally {
    scene.remove(model.object);
    if (parent) parent.add(model.object);
  }
}
