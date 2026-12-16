// Sprachwahl. Die Sprache steht synchron fest, bevor ein Modul Texte liest
// (manche Komponenten lesen `t` schon beim Laden). Ein Wechsel lädt daher
// die Oberfläche neu. Gespeichert wird die Wahl im localStorage; das Backend
// bekommt die aufgelöste Sprache für das Tray-Menü (`set_ui_language`).
import type { Locale } from "date-fns";
import { de as dateDe, enUS as dateEn } from "date-fns/locale";
import { de, type Messages } from "./de";
import { en } from "./en";

export type { Messages };
export type Language = "de" | "en";
export type LanguagePref = "system" | Language;

const STORAGE_KEY = "prints-language";

export function readLanguagePref(): LanguagePref {
  try {
    const v = localStorage.getItem(STORAGE_KEY);
    return v === "de" || v === "en" ? v : "system";
  } catch {
    return "system";
  }
}

/** „System“: Deutsch, wenn die bevorzugte Systemsprache Deutsch ist, sonst Englisch. */
export function resolveLanguage(pref: LanguagePref, systemLanguage = navigator.language ?? "de"): Language {
  if (pref !== "system") return pref;
  return systemLanguage.toLowerCase().startsWith("de") ? "de" : "en";
}

export function storeLanguagePref(pref: LanguagePref): void {
  try {
    if (pref === "system") localStorage.removeItem(STORAGE_KEY);
    else localStorage.setItem(STORAGE_KEY, pref);
  } catch {
    // localStorage nicht verfügbar → bleibt bei der Systemsprache
  }
}

export const language: Language = resolveLanguage(readLanguagePref());
/** Aktive Texte. */
export const t: Messages = language === "en" ? en : de;
/** Für toLocaleString & Co. */
export const numberLocale = language === "en" ? "en-US" : "de-DE";
export const dateLocale: Locale = language === "en" ? dateEn : dateDe;
