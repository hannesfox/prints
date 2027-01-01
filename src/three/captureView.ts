// Aktuelle 3D-Ansicht als quadratisches Titelbild mit transparentem Hintergrund.

export interface Bounds {
  x: number;
  y: number;
  width: number;
  height: number;
}

/** Kleinstes Rechteck um alle sichtbaren Pixel (RGBA), `null` bei leerem Bild. */
export function contentBounds(data: Uint8ClampedArray, width: number, height: number): Bounds | null {
  let [minX, minY, maxX, maxY] = [width, height, -1, -1];
  for (let y = 0; y < height; y++) {
    for (let x = 0; x < width; x++) {
      if (data[(y * width + x) * 4 + 3] === 0) continue;
      if (x < minX) minX = x;
      if (x > maxX) maxX = x;
      if (y < minY) minY = y;
      if (y > maxY) maxY = y;
    }
  }
  return maxX < 0 ? null : { x: minX, y: minY, width: maxX - minX + 1, height: maxY - minY + 1 };
}

/** Rand um das Modell, Anteil der längeren Seite */
const MARGIN = 0.08;

/** Schneidet die Aufnahme auf das Modell zu und setzt es mittig in ein Quadrat. */
export async function squareImage(view: HTMLCanvasElement): Promise<Blob> {
  const box = contentBounds(
    view.getContext("2d")?.getImageData(0, 0, view.width, view.height).data ?? new Uint8ClampedArray(),
    view.width,
    view.height,
  );
  if (!box) throw new Error("Die Ansicht ist leer");
  const size = Math.ceil(Math.max(box.width, box.height) * (1 + 2 * MARGIN));
  const out = document.createElement("canvas");
  out.width = size;
  out.height = size;
  const [x, y] = [(size - box.width) / 2, (size - box.height) / 2];
  out.getContext("2d")?.drawImage(view, box.x, box.y, box.width, box.height, x, y, box.width, box.height);
  const blob = await new Promise<Blob | null>((res) => out.toBlob(res, "image/png"));
  if (!blob) throw new Error("PNG konnte nicht erzeugt werden");
  return blob;
}
