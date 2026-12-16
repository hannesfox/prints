/** macOS? (für Titlebar-Overlay mit Ampel-Buttons) */
export const isMac = /Mac/i.test(navigator.userAgent);

export const isWindows = /Windows/i.test(navigator.userAgent);

import { t } from "@/i18n";

/** Plattform-Schlüssel für Texte wie „Finder“ / „Explorer“ / „Dateimanager“. */
export const platformKey: "mac" | "windows" | "linux" = isMac ? "mac" : isWindows ? "windows" : "linux";

/** „Finder“ / „Explorer“ / „Dateimanager“ */
export const fileManagerName = t.slicer.fileManager[platformKey];
