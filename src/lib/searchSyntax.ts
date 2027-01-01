// Einfache Suchsyntax: „benchy tag:deko typ:stl nach:2026-01-01 vor:2026-06-30 ist:favorit“
// (englisch: type:, after:, before:, is:favorite).
import type { FileKind } from "@/api/types";

// Deutsche und englische Schlüsselwörter (Oberfläche zweisprachig)
const AFTER = new Set(["nach", "ab", "after", "from"]);
const BEFORE = new Set(["vor", "bis", "before", "until"]);

export interface ParsedSearch {
  /** Restlicher Freitext */
  text: string;
  tags: string[];
  kinds: FileKind[];
  /** Lokales Datum JJJJ-MM-TT, inklusive */
  after: string | null;
  /** Lokales Datum JJJJ-MM-TT, inklusive */
  before: string | null;
  favorites: boolean;
}

const KIND: Record<string, FileKind> = {
  "3mf": "3mf",
  stl: "stl",
  step: "step",
  stp: "step",
  obj: "obj",
  gcode: "gcode",
  "g-code": "gcode",
  bgcode: "gcode",
};
const DATE = /^\d{4}-\d{2}-\d{2}$/;

/** Zerlegt die Eingabe in Wörter; "…" hält Leerzeichen zusammen (auch nach „tag:“). */
function tokens(input: string): string[] {
  const out: string[] = [];
  const re = /(\S+?:)?"([^"]*)"?|\S+/g;
  for (const m of input.matchAll(re)) {
    out.push(m[2] !== undefined ? `${m[1] ?? ""}${m[2]}` : m[0]);
  }
  return out;
}

export function parseSearch(input: string): ParsedSearch {
  const result: ParsedSearch = { text: "", tags: [], kinds: [], after: null, before: null, favorites: false };
  const rest: string[] = [];
  for (const tok of tokens(input)) {
    const i = tok.indexOf(":");
    const key = i > 0 ? tok.slice(0, i).toLowerCase() : "";
    const value = i > 0 ? tok.slice(i + 1).trim() : "";
    if ((key === "tag" || key === "tags") && value) result.tags.push(value);
    else if (tok.startsWith("#") && tok.length > 1) result.tags.push(tok.slice(1));
    else if ((key === "typ" || key === "type") && KIND[value.toLowerCase()]) {
      const k = KIND[value.toLowerCase()];
      if (!result.kinds.includes(k)) result.kinds.push(k);
    } else if (AFTER.has(key) && DATE.test(value)) result.after = value;
    else if (BEFORE.has(key) && DATE.test(value)) result.before = value;
    else if ((key === "ist" || key === "is") && /^fav/i.test(value)) result.favorites = true;
    else rest.push(tok);
  }
  result.text = rest.join(" ");
  return result;
}
