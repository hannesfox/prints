/** macOS? (für Titlebar-Overlay mit Ampel-Buttons) */
export const isMac = /Mac/i.test(navigator.userAgent);

export const isWindows = /Windows/i.test(navigator.userAgent);

/** „Finder“ / „Explorer“ / „Dateimanager“ */
export const fileManagerName = isMac ? "Finder" : isWindows ? "Explorer" : "Dateimanager";
