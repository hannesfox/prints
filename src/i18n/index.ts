// Sprachwahl. Die Sprache steht synchron fest, bevor ein Modul Texte liest
// (manche Komponenten lesen `t` schon beim Laden). Ein Wechsel lädt daher
// die Oberfläche neu. Gespeichert wird die Wahl im localStorage; das Backend
// bekommt die aufgelöste Sprache für das Tray-Menü (`set_ui_language`).
import type { Locale } from "date-fns";
import {
  bs as dateBs,
  cs as dateCs,
  de as dateDe,
  enUS as dateEn,
  es as dateEs,
  fr as dateFr,
  hu as dateHu,
  it as dateIt,
  ja as dateJa,
  pl as datePl,
  ptBR as datePt,
  uk as dateUk,
  zhCN as dateZh,
} from "date-fns/locale";
import { bs } from "./bs";
import { cs } from "./cs";
import { de, type Messages } from "./de";
import { en } from "./en";
import { es } from "./es";
import { fr } from "./fr";
import { hu } from "./hu";
import { it } from "./it";
import { ja } from "./ja";
import { pl } from "./pl";
import { pt } from "./pt";
import { uk } from "./uk";
import { zh } from "./zh";

export type { Messages };

interface LanguageInfo {
  /** Name in der eigenen Sprache (für die Auswahl) */
  name: string;
  messages: Messages;
  /** BCP-47 für toLocaleString & Co. */
  locale: string;
  date: Locale;
}

export const LANGUAGES = {
  de: { name: "Deutsch", messages: de, locale: "de-DE", date: dateDe },
  en: { name: "English", messages: en, locale: "en-US", date: dateEn },
  bs: { name: "Bosanski", messages: bs, locale: "bs-BA", date: dateBs },
  cs: { name: "Čeština", messages: cs, locale: "cs-CZ", date: dateCs },
  es: { name: "Español", messages: es, locale: "es-ES", date: dateEs },
  fr: { name: "Français", messages: fr, locale: "fr-FR", date: dateFr },
  it: { name: "Italiano", messages: it, locale: "it-IT", date: dateIt },
  hu: { name: "Magyar", messages: hu, locale: "hu-HU", date: dateHu },
  pl: { name: "Polski", messages: pl, locale: "pl-PL", date: datePl },
  pt: { name: "Português (Brasil)", messages: pt, locale: "pt-BR", date: datePt },
  uk: { name: "Українська", messages: uk, locale: "uk-UA", date: dateUk },
  zh: { name: "简体中文", messages: zh, locale: "zh-CN", date: dateZh },
  ja: { name: "日本語", messages: ja, locale: "ja-JP", date: dateJa },
} satisfies Record<string, LanguageInfo>;

export type Language = keyof typeof LANGUAGES;
export type LanguagePref = "system" | Language;

const STORAGE_KEY = "prints-language";

const isLanguage = (v: string): v is Language => Object.hasOwn(LANGUAGES, v);

export function readLanguagePref(): LanguagePref {
  try {
    const v = localStorage.getItem(STORAGE_KEY);
    return v && isLanguage(v) ? v : "system";
  } catch {
    return "system";
  }
}

/**
 * „System“: die erste bevorzugte Systemsprache, die Prints kann
 * (nur der Sprachteil zählt: „de-AT“ → Deutsch, „pt-PT“ → Portugiesisch),
 * sonst Englisch. Serbisch/Kroatisch werden Bosnisch zugeordnet.
 */
export function resolveLanguage(
  pref: LanguagePref,
  systemLanguages: readonly string[] = navigator.languages?.length ? navigator.languages : [navigator.language ?? "en"],
): Language {
  if (pref !== "system") return pref;
  for (const tag of systemLanguages) {
    const base = tag.toLowerCase().split(/[-_]/)[0] ?? "";
    if (isLanguage(base)) return base;
    if (base === "hr" || base === "sr") return "bs";
  }
  return "en";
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
const active: LanguageInfo = LANGUAGES[language];
/** Aktive Texte. */
export const t: Messages = active.messages;
/** Für toLocaleString & Co. */
export const numberLocale = active.locale;
export const dateLocale: Locale = active.date;
