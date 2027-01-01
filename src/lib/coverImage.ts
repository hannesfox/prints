/** Längste Kante eines eigenen Titelbilds in Pixeln. */
const MAX_EDGE = 1024;

/** Verkleinert ein Bild (z. B. ein Handyfoto) und liefert PNG oder JPEG. */
export async function prepareCoverImage(file: File): Promise<Uint8Array> {
  const url = URL.createObjectURL(file);
  try {
    const img = new Image();
    img.src = url;
    await img.decode();
    const scale = Math.min(1, MAX_EDGE / Math.max(img.naturalWidth, img.naturalHeight));
    const canvas = document.createElement("canvas");
    canvas.width = Math.max(1, Math.round(img.naturalWidth * scale));
    canvas.height = Math.max(1, Math.round(img.naturalHeight * scale));
    const ctx = canvas.getContext("2d");
    if (!ctx) throw new Error("Canvas nicht verfügbar");
    ctx.drawImage(img, 0, 0, canvas.width, canvas.height);
    // PNG behält Transparenz, Fotos werden als JPEG viel kleiner.
    const type = file.type === "image/png" ? "image/png" : "image/jpeg";
    const blob = await new Promise<Blob | null>((res) => canvas.toBlob(res, type, 0.88));
    if (!blob) throw new Error("Bild konnte nicht erzeugt werden");
    return new Uint8Array(await blob.arrayBuffer());
  } finally {
    URL.revokeObjectURL(url);
  }
}
