// Druckbahnen (G-Code) als Linien. Die Helligkeit folgt der Richtung jeder Bahn,
// damit der Körper ohne echte Flächen trotzdem räumlich wirkt.
import { BufferAttribute, BufferGeometry, LineBasicMaterial, LineSegments } from "three";

const BASE = [70, 150, 235] as const;

export function toolpathObject(buf: ArrayBuffer): LineSegments {
  const position = new Float32Array(buf);
  const color = new Uint8Array(position.length);
  for (let i = 0; i + 5 < position.length; i += 6) {
    const dx = position[i + 3] - position[i];
    const dy = position[i + 4] - position[i + 1];
    const len = Math.hypot(dx, dy) || 1;
    // Normale der Wand = quer zur Bahn; Licht von schräg vorne.
    const shade = 0.45 + 0.55 * Math.abs((dy * 0.45 - dx * 0.9) / len);
    for (let c = 0; c < 6; c++) color[i + c] = BASE[c % 3] * shade;
  }
  const geometry = new BufferGeometry();
  geometry.setAttribute("position", new BufferAttribute(position, 3));
  geometry.setAttribute("color", new BufferAttribute(color, 3, true));
  return new LineSegments(geometry, new LineBasicMaterial({ vertexColors: true }));
}
