// Alle UI-Texte. Weitere Sprachen später als gleich aufgebaute Dateien.
export const de = {
  app: {
    name: "PrintVault",
  },
  common: {
    back: "Zurück",
    next: "Weiter",
    cancel: "Abbrechen",
    close: "Schließen",
    choose: "Auswählen…",
    unknownError: "Unbekannter Fehler",
  },
  onboarding: {
    welcomeTitle: "Willkommen bei PrintVault",
    welcomeText:
      "Deine 3D-Druckdateien an einem Ort – automatisch sortiert, mit vollständigem Versionsverlauf.",
    start: "Los geht's",
    folderTitle: "Bibliotheksordner wählen",
    folderText:
      "In diesem Ordner sammelt PrintVault deine Projekte. Speichere Dateien aus deinem Slicer einfach hierhin – sie werden automatisch einsortiert.",
    folderSuggestion: "Vorschlag verwenden",
    folderChoose: "Anderen Ordner wählen…",
    folderDialogTitle: "Bibliotheksordner wählen",
    filesTitle: "Gefundene Dateien",
    filesFound: (n: number) =>
      n === 1 ? "1 Datei gefunden" : `${n} Dateien gefunden`,
    filesNone: "Der Ordner enthält noch keine 3D-Dateien.",
    filesExisting: (n: number) =>
      `Dieser Ordner ist bereits eine PrintVault-Bibliothek mit ${n} ${n === 1 ? "Projekt" : "Projekten"}.`,
    filesExplain:
      "Lose Dateien bekommen je einen Projektordner „Name_Datum“. Bestehende Unterordner können unverändert als Projekte übernommen werden.",
    subfoldersAsProjects: "Unterordner als Projekte übernehmen",
    importLater: "Der Import wird in einer kommenden Version ergänzt.",
    doneTitle: "Alles bereit",
    doneText: "Deine Bibliothek ist eingerichtet.",
    finish: "Zur Bibliothek",
  },
  sidebar: {
    library: "Bibliothek",
    all: "Alle",
    favorites: "Favoriten",
    recent: "Zuletzt geändert",
    fileTypes: "Dateitypen",
    tags: "Tags",
    settings: "Einstellungen",
    collapse: "Seitenleiste einklappen",
    expand: "Seitenleiste ausklappen",
  },
  library: {
    emptyTitle: "Noch keine Projekte",
    emptyText: (folder: string) =>
      `Speichere eine Datei aus deinem Slicer in ${folder} – sie erscheint hier automatisch.`,
    openError: "Die Bibliothek konnte nicht geöffnet werden.",
    chooseOther: "Anderen Ordner wählen…",
  },
  settings: {
    title: "Einstellungen",
    general: "Allgemein",
    library: "Bibliothek",
    appearance: "Erscheinungsbild",
    themeSystem: "System",
    themeLight: "Hell",
    themeDark: "Dunkel",
    libraryFolder: "Bibliotheksordner",
    changeFolder: "Ordner wechseln…",
    libraryId: "Bibliotheks-ID",
    projects: "Projekte",
    folderChanged: "Bibliotheksordner geändert",
  },
  theme: {
    toggle: "Hell/Dunkel umschalten",
  },
} as const;

export type Messages = typeof de;

/** Aktive Sprache. */
export const t: Messages = de;
