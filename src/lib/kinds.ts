import type { FileKind } from "@/api/types";

/** Unterstützte Dateitypen in Anzeigereihenfolge. */
export const KINDS: { id: FileKind; label: string }[] = [
  { id: "3mf", label: "3MF" },
  { id: "stl", label: "STL" },
  { id: "step", label: "STEP" },
  { id: "obj", label: "OBJ" },
  { id: "gcode", label: "G-Code" },
];

export const KIND_IDS = KINDS.map((k) => k.id);
