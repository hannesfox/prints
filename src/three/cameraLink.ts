// Synchronisierte Kameras für den Versionsvergleich.
import type { Camera, Vector3 } from "three";

export interface LinkedView {
  camera: Camera;
  controls: { target: Vector3; update: () => void };
  invalidate: () => void;
}

export class CameraLink {
  private views = new Set<LinkedView>();
  private syncing = false;

  add(view: LinkedView) {
    this.views.add(view);
    return () => this.views.delete(view);
  }

  /** Von einer Ansicht ausgelöst: alle anderen übernehmen Position und Ziel. */
  sync(from: LinkedView) {
    if (this.syncing) return;
    this.syncing = true;
    for (const v of this.views) {
      if (v === from) continue;
      v.camera.position.copy(from.camera.position);
      v.camera.quaternion.copy(from.camera.quaternion);
      v.controls.target.copy(from.controls.target);
      v.controls.update();
      v.invalidate();
    }
    this.syncing = false;
  }
}
